use std::path::{Path, PathBuf};
use std::time::Duration;

use chromiumoxide::Handler;
use chromiumoxide::Page;
use chromiumoxide::browser::{Browser, BrowserConfig};
use futures::StreamExt;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::error::{MuseError, Result};

const SETTLE: Duration = Duration::from_millis(2500);
const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);
const SCRIPT_TIMEOUT: Duration = Duration::from_secs(90);
const SCRIPT_TIMED_OUT: &str = "page script timed out";

/// Result of running a script on a page: the decoded value and where the page ended up
/// (redirects to a login form show up here).
pub struct ScriptRun<T> {
    pub value: T,
    pub final_url: String,
}

/// One Chrome process over a persistent profile, launched lazily and shared by all
/// site adapters. Headless for searches; headed only while the user logs in.
///
/// Chrome allows one process per profile, yet every MCP client session starts its own
/// `muse serve`. So before launching, Muse attaches to a Chrome already running on the
/// profile (found through the `DevToolsActivePort` file Chrome writes there) and leaves
/// it open on shutdown; only the process that launched Chrome closes it.
pub struct Chromium {
    executable: Option<PathBuf>,
    profile: PathBuf,
    live: Mutex<Option<Live>>,
}

struct Live {
    browser: Browser,
    pump: JoinHandle<()>,
    user_agent: String,
    owned: bool,
}

impl Chromium {
    pub fn new(executable: Option<&Path>, profile: &Path) -> Self {
        Self { executable: executable.map(Path::to_path_buf), profile: profile.to_path_buf(), live: Mutex::new(None) }
    }

    /// Opens `url` in a fresh tab, waits for it to settle, evaluates `script`
    /// (which must resolve to a JSON string) and closes the tab.
    /// A tab that dies mid-run (a site navigating itself, a renderer crash) is retried once.
    pub async fn run_script<T: DeserializeOwned>(&self, url: &str, script: &str) -> Result<ScriptRun<T>> {
        match self.run_once(url, script).await {
            Err(MuseError::Browser(reason)) if reason != SCRIPT_TIMED_OUT => {
                tracing::debug!(url, %reason, "retrying page");
                self.run_once(url, script).await
            }
            other => other,
        }
    }

    async fn run_once<T: DeserializeOwned>(&self, url: &str, script: &str) -> Result<ScriptRun<T>> {
        let page = self.open(url).await?;
        let outcome = Self::evaluate(&page, script).await;
        let final_url = page.url().await.ok().flatten().unwrap_or_else(|| url.to_owned());
        let _ = page.close().await;
        Ok(ScriptRun { value: outcome?, final_url })
    }

    /// Shows a real window on `url` so the user can sign in; the cookies land in the
    /// shared profile. Returns once the window is closed or the time limit passes.
    pub async fn interactive(&self, url: &str) -> Result<()> {
        let mut slot = self.live.lock().await;
        if let Some(live) = slot.take() {
            live.shutdown().await;
        }
        let mut live = self.launch(false).await?;
        live.browser.new_page(url).await?;
        let closed = tokio::time::timeout(LOGIN_WINDOW, live.browser.wait()).await;
        if closed.is_err() {
            let _ = live.browser.close().await;
        }
        live.pump.abort();
        Ok(())
    }

    pub async fn shutdown(&self) {
        if let Some(live) = self.live.lock().await.take() {
            live.shutdown().await;
        }
    }

    async fn open(&self, url: &str) -> Result<Page> {
        let mut slot = self.live.lock().await;
        if slot.as_ref().is_some_and(|l| l.pump.is_finished()) {
            *slot = None;
        }
        if slot.is_none() {
            *slot = Some(match self.attach().await {
                Some(live) => live,
                None => self.launch(true).await?,
            });
        }
        let Some(live) = slot.as_ref() else {
            return Err(MuseError::Browser("browser failed to start".into()));
        };
        let page = live.browser.new_page("about:blank").await?;
        page.set_user_agent(live.user_agent.as_str()).await?;
        drop(slot);
        page.goto(url).await?;
        tokio::time::sleep(SETTLE).await;
        Ok(page)
    }

    async fn evaluate<T: DeserializeOwned>(page: &Page, script: &str) -> Result<T> {
        let run = tokio::time::timeout(SCRIPT_TIMEOUT, page.evaluate(script))
            .await
            .map_err(|_| MuseError::Browser(SCRIPT_TIMED_OUT.into()))??;
        let json: String = run.into_value()?;
        Ok(serde_json::from_str(&json)?)
    }

    async fn launch(&self, headless: bool) -> Result<Live> {
        let mut config = BrowserConfig::builder()
            .user_data_dir(&self.profile)
            .window_size(1400, 1000)
            .viewport(None)
            .request_timeout(SCRIPT_TIMEOUT)
            .arg("--disable-blink-features=AutomationControlled")
            .arg("--no-first-run")
            .arg("--no-default-browser-check");
        config = if headless { config.new_headless_mode() } else { config.with_head() };
        if let Some(exe) = &self.executable {
            config = config.chrome_executable(exe);
        }
        let config = config.build().map_err(MuseError::Browser)?;
        let (browser, handler) = Browser::launch(config).await.map_err(|err| {
            MuseError::Browser(format!(
                "Chrome did not start on profile {}; another Chrome holds it, such as an open muse login window ({err})",
                self.profile.display()
            ))
        })?;
        Live::start(browser, handler, true).await
    }

    /// Connects to a Chrome another muse process left running on this profile.
    async fn attach(&self) -> Option<Live> {
        let port_file = std::fs::read_to_string(self.profile.join("DevToolsActivePort")).ok()?;
        let mut lines = port_file.lines().map(str::trim);
        let (port, path) = (lines.next()?, lines.next()?);
        let (browser, handler) = Browser::connect(format!("ws://127.0.0.1:{port}{path}")).await.ok()?;
        tracing::debug!(port, "attached to running Chrome");
        Live::start(browser, handler, false).await.ok()
    }
}

impl Live {
    async fn start(browser: Browser, mut handler: Handler, owned: bool) -> Result<Self> {
        let pump = tokio::spawn(async move { while handler.next().await.is_some() {} });
        let user_agent = browser.user_agent().await?.replace("HeadlessChrome", "Chrome");
        Ok(Self { browser, pump, user_agent, owned })
    }

    /// Closes Chrome if this process launched it; otherwise only disconnects.
    async fn shutdown(mut self) {
        if self.owned {
            let _ = self.browser.close().await;
            let _ = self.browser.wait().await;
        }
        self.pump.abort();
    }
}
