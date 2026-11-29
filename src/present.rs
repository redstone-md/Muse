//! Plain-text renderings shared by the MCP tools and the CLI.

use std::fmt::Write as _;

use crate::app::{Board, SearchReport, Viewed};
use crate::domain::{Inspiration, SourceId};

pub struct Text;

impl Text {
    pub fn search(heading: &str, report: &SearchReport) -> String {
        let mut out = format!("{heading}: {} results\n", report.items.len());
        for (source, err) in &report.failures {
            let _ = writeln!(out, "  ! {source}: {err}");
        }
        if !report.empty.is_empty() {
            let names: Vec<String> = report.empty.iter().map(ToString::to_string).collect();
            let _ = writeln!(out, "  - no matches on {}", names.join(", "));
        }
        for sheet in &report.sheets {
            let last = sheet.first + sheet.ids.len() - 1;
            let _ = writeln!(out, "sheet tiles {}-{last}: {}", sheet.first, sheet.path.display());
        }
        out.push('\n');
        Self::numbered(&mut out, &report.items);
        if report.items.is_empty() {
            out.push_str("Nothing found. Try a broader or English query, or other sources.\n");
        } else {
            out.push_str("\nTile numbers on the sheet match the list. Use ids with view, expand or board.\n");
        }
        out
    }

    pub fn expanded(parent: &Inspiration, report: &SearchReport) -> String {
        Self::search(&format!("{} opened", parent.summary()), report)
    }

    pub fn viewed(views: &[Viewed]) -> String {
        let mut out = String::new();
        for v in views {
            let (w, h) = v.picture.size();
            let _ = writeln!(out, "{} ({w}x{h}, saved {})", v.item.summary(), v.path.display());
        }
        out
    }

    pub fn board(board: &Board) -> String {
        format!(
            "Board saved: {} ({} items; board.jpg, board.md and full images)\n",
            board.dir.display(),
            board.items.len()
        )
    }

    pub fn sources() -> String {
        let mut out = String::from("key (id prefix) - good for\n");
        for s in SourceId::ALL {
            let p = s.profile();
            let default = if p.needs_login { "" } else { ", searched by default" };
            let _ = writeln!(out, "{} ({}) - {}{default}", p.key, p.prefix, p.good_for);
        }
        out
    }

    fn numbered(out: &mut String, items: &[Inspiration]) {
        for (n, item) in items.iter().enumerate() {
            let _ = writeln!(out, "{:>3}. {}", n + 1, item.summary());
        }
    }
}
