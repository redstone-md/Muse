//! MCP server: exposes the Muse use cases as tools over stdio.

use std::sync::Arc;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ErrorData, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::app::{Muse, SearchReport};
use crate::domain::{Query, SourceId};
use crate::error::MuseError;
use crate::media::Picture;
use crate::present::Text;

const DEFAULT_PER_SOURCE: usize = 12;
const DEFAULT_EXPAND: usize = 24;

const INSTRUCTIONS: &str = "Muse searches design and concept-art sites (Pinterest, Behance, Dribbble, ArtStation, Are.na, Cosmos, Savee) \
and returns numbered contact sheets you can look at. Workflow: search with short English visual keywords, read the sheet, \
then view promising ids at full size, expand a Behance/ArtStation/Dribbble id to see the whole project, and board the keepers. \
If a site reports a login is needed, call login with that source and ask the user to sign in in the window that opens.";

#[derive(Deserialize, JsonSchema)]
pub struct SearchArgs {
    /// Visual keywords, ideally English, e.g. "brutalist dashboard dark", "dwarven forge concept art".
    query: String,
    /// Source keys (see `sources`); omit for every site that works without login.
    #[serde(default)]
    sources: Vec<String>,
    /// Results wanted from each site, 1-40. Default 12.
    per_source: Option<usize>,
    /// Attach numbered contact sheet images. Default true.
    sheet: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ViewArgs {
    /// Up to 6 ids from search or expand, e.g. ["be-3", "pin-12"].
    ids: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ExpandArgs {
    /// Id of a project-like result (Behance, ArtStation, Dribbble, Are.na, Savee).
    id: String,
    /// Max images to collect from the page, 1-40. Default 24.
    limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct BoardArgs {
    /// Board title, also used for the folder name.
    name: String,
    /// Ids to include, in order, up to 60.
    ids: Vec<String>,
    /// Optional notes on direction, palette, what to take from each reference.
    notes: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct LoginArgs {
    /// Source key to sign in to, e.g. "pinterest" or "savee".
    source: String,
}

#[derive(Clone)]
pub struct MuseServer {
    muse: Arc<Muse>,
}

#[tool_router]
impl MuseServer {
    pub fn new(muse: Arc<Muse>) -> Self {
        Self { muse }
    }

    #[tool(
        description = "Search inspiration sites in parallel. Returns a numbered list with ids and contact sheet images whose tile numbers match the list."
    )]
    async fn search(&self, Parameters(args): Parameters<SearchArgs>) -> Result<CallToolResult, ErrorData> {
        let query = Query::parse(&args.query).map_err(fault)?;
        let sources = SourceId::parse_list(&args.sources).map_err(fault)?;
        let per_source = args.per_source.unwrap_or(DEFAULT_PER_SOURCE);
        let report = self.muse.search(&query, &sources, per_source, args.sheet.unwrap_or(true)).await.map_err(fault)?;
        Ok(with_sheets(Text::search(&format!("\"{}\"", query.as_str()), &report), &report))
    }

    #[tool(
        description = "Open a result's page (a Behance project, ArtStation artwork, Dribbble shot...) and collect all its images as new ids with a contact sheet."
    )]
    async fn expand(&self, Parameters(args): Parameters<ExpandArgs>) -> Result<CallToolResult, ErrorData> {
        let (parent, report) = self.muse.expand(&args.id, args.limit.unwrap_or(DEFAULT_EXPAND)).await.map_err(fault)?;
        Ok(with_sheets(Text::expanded(&parent, &report), &report))
    }

    #[tool(
        description = "Look at up to 6 results at full resolution to study detail, rendering, palette and typography."
    )]
    async fn view(&self, Parameters(args): Parameters<ViewArgs>) -> Result<CallToolResult, ErrorData> {
        let views = self.muse.view(&args.ids).await.map_err(fault)?;
        let mut content = vec![ContentBlock::text(Text::viewed(&views))];
        content.extend(views.iter().map(|v| image(&v.picture)));
        Ok(CallToolResult::success(content))
    }

    #[tool(
        description = "Save chosen ids as a moodboard folder (board.jpg grid, board.md with links and credits, full-size images). Returns the board image."
    )]
    async fn board(&self, Parameters(args): Parameters<BoardArgs>) -> Result<CallToolResult, ErrorData> {
        let board = self.muse.board(&args.name, &args.ids, args.notes.as_deref()).await.map_err(fault)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(Text::board(&board)), image(&board.sheet)]))
    }

    #[tool(
        description = "Open a visible browser window on a site's login page using Muse's own profile. The user signs in and closes the window; the call returns then."
    )]
    async fn login(&self, Parameters(args): Parameters<LoginArgs>) -> Result<CallToolResult, ErrorData> {
        let source: SourceId = args.source.parse().map_err(|e: String| fault(MuseError::Invalid(e)))?;
        self.muse.login(source).await.map_err(fault)?;
        Ok(CallToolResult::success(vec![ContentBlock::text(format!("{source} window closed; the session is saved."))]))
    }

    #[tool(description = "List the sources Muse can search, their id prefixes and what each is good for.")]
    async fn sources(&self) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![ContentBlock::text(Text::sources())]))
    }
}

#[tool_handler]
impl ServerHandler for MuseServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(INSTRUCTIONS)
            .with_server_info(Implementation::new("muse", env!("CARGO_PKG_VERSION")))
    }
}

impl MuseServer {
    /// Serves on stdin/stdout until the client disconnects.
    pub async fn run(self) -> anyhow::Result<()> {
        self.serve(rmcp::transport::io::stdio()).await?.waiting().await?;
        Ok(())
    }
}

fn with_sheets(text: String, report: &SearchReport) -> CallToolResult {
    let mut content = vec![ContentBlock::text(text)];
    content.extend(report.sheets.iter().map(|s| image(&s.picture)));
    CallToolResult::success(content)
}

fn image(picture: &Picture) -> ContentBlock {
    ContentBlock::image(picture.base64(), "image/jpeg")
}

fn fault(err: MuseError) -> ErrorData {
    if err.is_caller_fault() {
        ErrorData::invalid_params(err.to_string(), None)
    } else {
        ErrorData::internal_error(err.to_string(), None)
    }
}
