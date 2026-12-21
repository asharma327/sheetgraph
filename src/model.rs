//! Source-agnostic, full-fidelity workbook model. Every backend (Google Sheets,
//! xlsx, csv) converts into this; analysis and rendering only ever see this.

use crate::a1::Rect;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Workbook {
    pub source: Source,
    pub sheets: Vec<Sheet>,
    pub named_ranges: Vec<NamedRange>,
    /// Deduplicated cell styles, referenced by `Cell::s`.
    pub styles: Vec<Style>,
    /// Deduplicated data-validation rules, referenced by `Cell::dv`.
    pub validations: Vec<Validation>,
    /// Macros, Apps Script projects, VBA modules.
    pub scripts: Vec<Script>,
    /// Connected Sheets / BigQuery / Looker data sources, kept raw.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data_sources: Vec<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub developer_metadata: Vec<serde_json::Value>,
    /// Other workbooks this one references (Excel external links). Formulas
    /// name them as `'[file]Sheet'!A1`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_links: Vec<ExternalLink>,
    /// Document properties: title, author, description, … then custom ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<(String, String)>,
    /// Calculation settings, when not the default (automatic, no iteration).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calc: Option<Calc>,
    /// Sheets can't be added, removed, renamed or unhidden.
    #[serde(default, skip_serializing_if = "is_false")]
    pub structure_locked: bool,
    /// Data connections: databases, web queries, text imports, Power Query.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connections: Vec<Connection>,
    /// Discussion comments the source doesn't tie to a cell (Google Drive
    /// comments). Excel comments are cell notes ([`Cell::note`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
    /// Image files in the source (pictures, in-cell pictures, header logos),
    /// saved under `media/` next to workbook.json.gz.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<MediaFile>,
    /// Anything the backend could not extract, so consumers know what is missing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Source {
    /// "gsheet" | "xlsx" | "xlsm" | "xls" | "ods" | "csv"
    pub kind: String,
    /// Spreadsheet id or file path.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sheet {
    pub name: String,
    pub index: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// Hidden so that only macro code can unhide it (Excel `veryHidden`); also `hidden`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub very_hidden: bool,
    /// GRID, OBJECT (chart sheet), DATA_SOURCE
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    /// Allocated grid size (not the used range).
    pub grid_rows: u32,
    pub grid_cols: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub frozen_rows: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub frozen_cols: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_color: Option<String>,
    /// The sheet's VBA code name (`Sheet1`), which macros can use in place of
    /// `Worksheets("Data")` and which names the sheet's own code module.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_name: Option<String>,
    /// Sparse, sorted by (row, col).
    pub cells: Vec<Cell>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<Rect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cond_formats: Vec<CondFormat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protected: Vec<Protected>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charts: Vec<Chart>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pivots: Vec<Pivot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_rows: Vec<(u32, u32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_cols: Vec<(u32, u32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banded: Vec<Rect>,
    /// Columns not at the sheet's default width: (first, last, pixels).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub col_widths: Vec<(u32, u32, u32)>,
    /// Rows not at the default height: (first, last, pixels).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_heights: Vec<(u32, u32, u32)>,
    /// Gridlines turned off: laid out as a page or form rather than a grid.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_gridlines: bool,
    /// Grouped rows and columns, which can be collapsed to their summary.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outlines: Vec<Outline>,
    /// Excel tables (ListObjects); formulas reach them as `Name[Column]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<Table>,
    /// Pictures, shapes, text boxes and form controls placed over the grid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<Shape>,
    /// Rows summarized instead of kept, when the workbook was too big to hold
    /// whole (see [`crate::xlsx::CELL_BUDGET`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elided: Option<Elided>,
}

/// A run of rows whose cells are not in [`Sheet::cells`] (formulas excepted, up
/// to a cap), with every column's values totalled instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Elided {
    /// First and last summarized row, 0-based and inclusive.
    pub rows: (u32, u32),
    /// Non-empty cells in those rows that are not in `cells`.
    pub cells: u64,
    /// Of those, formula cells (only once the cap on kept formulas is reached).
    pub formulas: u64,
    pub cols: Vec<ColStats>,
}

/// Running totals for one column of summarized rows.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ColStats {
    pub col: u32,
    pub filled: u64,
    pub formulas: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nums: Option<Span>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dates: Option<Span>,
    /// Text values with how often each appears, most frequent first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub texts: Vec<(String, u64)>,
    pub text_cells: u64,
    /// More distinct texts appeared than `texts` lists; their cells are still
    /// counted in `text_cells`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub more_texts: bool,
    pub bools: u64,
    pub errors: u64,
}

/// Count and extremes of a column's numbers or dates, with how each extreme displays.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Span {
    pub n: u64,
    pub lo: f64,
    pub lo_text: String,
    pub hi: f64,
    pub hi_text: String,
}

impl Span {
    pub fn add(span: &mut Option<Span>, v: f64, text: impl FnOnce() -> String) {
        match span {
            None => {
                let t = text();
                *span = Some(Span { n: 1, lo: v, lo_text: t.clone(), hi: v, hi_text: t });
            }
            Some(s) => {
                s.n += 1;
                if v < s.lo {
                    s.lo = v;
                    s.lo_text = text();
                } else if v > s.hi {
                    s.hi = v;
                    s.hi_text = text();
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Cell {
    pub r: u32,
    pub c: u32,
    #[serde(default, skip_serializing_if = "Value::is_empty")]
    pub v: Value,
    /// Formula text including the leading '='.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f: Option<String>,
    /// Display text, only stored when it differs from the plain rendering of `v`
    /// (dates, currency, percentages...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dv: Option<u32>,
    /// Note or comment thread, each message as `Author: text` when the
    /// author is known, replies after `\n↳ `.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Text whose formatting changes partway (one word bold, say), as runs.
    /// Only kept when the runs differ from each other.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Run>,
    /// A picture in the cell, or a data type (stock, place, person chip).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obj: Option<CellObject>,
}

impl Cell {
    pub fn is_blank(&self) -> bool {
        self.v.is_empty() && self.f.is_none() && self.obj.is_none()
    }
    /// What a person would see in the cell.
    pub fn display(&self) -> String {
        match (&self.t, &self.obj) {
            (Some(t), _) => t.clone(),
            (None, Some(o)) if self.v.is_empty() => match &o.text {
                Some(t) => format!("[{}: {t}]", o.kind),
                None => format!("[{}]", o.kind),
            },
            _ => self.v.to_string(),
        }
    }
}

/// A stretch of a cell's text with its own formatting (only the font
/// properties of [`Style`] are used).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Run {
    pub text: String,
    #[serde(default, skip_serializing_if = "Style::is_plain")]
    pub f: Style,
}

/// Whether runs differ in emphasis (bold, italic, underline, strike, colour).
/// Runs that only switch font or size are mostly font fallback for another
/// script, and aren't worth keeping.
pub fn runs_differ(runs: &[Run]) -> bool {
    let key = |r: &Run| (r.f.bold, r.f.italic, r.f.underline, r.f.strike, r.f.fg.clone());
    runs.iter().any(|r| key(r) != key(&runs[0]))
}

/// What a cell holds besides a plain value.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CellObject {
    /// "image" (a picture in the cell), "entity" (Excel linked data type such
    /// as Stocks or Geography), "person", "file", "link" (Google smart chips).
    pub kind: String,
    /// Alt text of a picture, or the data type's display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// A picture's image file ([`MediaFile::path`]), or a chip's URL / email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// A data type's fields (`Price = 412.5`, `Population = 67750000`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(untagged)]
pub enum Value {
    #[default]
    Empty,
    Num(f64),
    Bool(bool),
    Str(String),
    Err { err: String },
}

impl Value {
    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Empty => Ok(()),
            Value::Num(n) => write!(f, "{}", fmt_num(*n)),
            Value::Bool(b) => write!(f, "{}", if *b { "TRUE" } else { "FALSE" }),
            Value::Str(s) => write!(f, "{s}"),
            Value::Err { err } => write!(f, "{err}"),
        }
    }
}

pub fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{:.6}", n);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Visual formatting, flattened to the properties that carry meaning for a reader.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Style {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_fmt: Option<String>,
    /// DATE, TIME, DATE_TIME, CURRENCY, PERCENT, NUMBER, TEXT, SCIENTIFIC
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub strike: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    /// Which sides have a border and its line: `box thin`, `bottom double`,
    /// `top thin, bottom double`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h_align: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    /// Left editable when the sheet is protected (cells are locked by default).
    #[serde(default, skip_serializing_if = "is_false")]
    pub unlocked: bool,
    /// The formula is hidden from the formula bar when the sheet is protected.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_formula: bool,
    /// Named cell style other than Normal ("Input", "Calculation", "Good", a custom one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_style: Option<String>,
}

/// `box thin` when all four sides share a line, else the sides grouped by
/// line: `top thin, bottom double`. None without any side.
pub fn border_desc(sides: &[(&str, String)]) -> Option<String> {
    if sides.is_empty() {
        return None;
    }
    if sides.len() == 4 && sides.iter().all(|(_, l)| *l == sides[0].1) {
        return Some(format!("box {}", sides[0].1));
    }
    let mut groups: Vec<(Vec<&str>, &str)> = Vec::new();
    for (side, line) in sides {
        match groups.iter_mut().find(|(_, l)| l == line) {
            Some(g) => g.0.push(side),
            None => groups.push((vec![side], line)),
        }
    }
    Some(groups.iter().map(|(s, l)| format!("{} {l}", s.join("+"))).collect::<Vec<_>>().join(", "))
}

impl Style {
    pub fn is_plain(&self) -> bool {
        *self == Style::default()
    }

    pub fn is_date(&self) -> bool {
        matches!(self.num_type.as_deref(), Some("DATE" | "DATE_TIME" | "TIME"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Validation {
    /// e.g. ONE_OF_LIST, ONE_OF_RANGE, NUMBER_BETWEEN, CUSTOM_FORMULA, BOOLEAN (checkbox)
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub strict: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub dropdown: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NamedRange {
    pub name: String,
    /// A1 reference including sheet, e.g. `'Revenue Input'!A1:R100`, or the
    /// formula a name stands for (a constant, an expression, a LAMBDA).
    pub range: String,
    /// The sheet a name is local to; None for workbook-wide names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CondFormat {
    pub ranges: Vec<Rect>,
    /// Human-readable rule, e.g. `NUMBER_LESS 0 → fg#FF0000` or `=$C2>100 → bg#F4CCCC`.
    pub rule: String,
    /// Formulas the rule evaluates, each with a leading `=`, relative to the
    /// top-left cell of the first range.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formulas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Filter {
    pub range: Rect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Protected {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<Rect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub warning_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Chart {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    pub kind: String,
    /// Source ranges as A1 strings (may be on other sheets).
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Pivot {
    pub anchor: (u32, u32),
    pub source: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cols: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Table {
    pub name: String,
    /// Whole table including the header (and totals) rows.
    pub range: Rect,
    pub columns: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub totals: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExternalLink {
    /// File name as it appears in formulas, e.g. `Budget 2026.xlsx`.
    pub name: String,
    /// Link target as stored (path or URL).
    pub target: String,
    /// Sheet names cached from the other workbook.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<String>,
}

/// How the workbook recalculates.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Calc {
    /// "automatic", "manual", "automatic except tables" (Excel); "on change",
    /// "on change and every minute", "on change and every hour" (Google).
    pub mode: String,
    /// Circular references are allowed and iterated.
    #[serde(default, skip_serializing_if = "is_false")]
    pub iterative: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_change: Option<f64>,
}

/// A run of grouped rows or columns (an outline level).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Outline {
    #[serde(default, skip_serializing_if = "is_false")]
    pub cols: bool,
    /// First and last row (or column), 0-based and inclusive.
    pub span: (u32, u32),
    /// 1 for an outer group, 2 for one inside it, …
    pub depth: u32,
    /// Collapsed: the group's rows or columns are hidden.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
}

/// Grouped spans from outline levels: `levels` holds (first, last, level)
/// with level > 0, sorted. A group is collapsed when `hidden` covers all of it.
pub fn outlines(levels: &[(u32, u32, u32)], hidden: &[(u32, u32)], cols: bool) -> Vec<Outline> {
    let mut hidden = hidden.to_vec();
    hidden.sort_unstable();
    let covered = |(a, b): (u32, u32)| {
        let mut next = a;
        for h in hidden.iter().filter(|h| h.1 >= a && h.0 <= b) {
            if h.0 > next {
                return false;
            }
            next = next.max(h.1.saturating_add(1));
        }
        next > b
    };
    let max = levels.iter().map(|l| l.2).max().unwrap_or(0);
    let mut out = Vec::new();
    for depth in 1..=max {
        let mut run: Option<(u32, u32)> = None;
        let mut flush = |run: Option<(u32, u32)>| {
            if let Some(span) = run {
                out.push(Outline { cols, span, depth, collapsed: covered(span) });
            }
        };
        for &(a, b, _) in levels.iter().filter(|l| l.2 >= depth) {
            run = match run {
                Some((s, e)) if e + 1 == a => Some((s, b)),
                prev => {
                    flush(prev);
                    Some((a, b))
                }
            };
        }
        flush(run);
    }
    out.sort_by_key(|o| (o.span.0, o.depth));
    out
}

/// Add index `i` with value `v` to (first, last, value) spans built in order.
pub fn push_sized(spans: &mut Vec<(u32, u32, u32)>, i: u32, v: u32) {
    match spans.last_mut() {
        Some(last) if last.1 + 1 == i && last.2 == v => last.1 = i,
        _ => spans.push((i, i, v)),
    }
}

/// A comment thread on the file (see [`Workbook::comments`]).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Comment {
    pub author: String,
    pub text: String,
    /// What the commented cell showed when the comment was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted: Option<String>,
    /// The cell (`Sheet!A1`) that shows `quoted`, when exactly one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub resolved: bool,
    /// (author, text) of each reply.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replies: Vec<(String, String)>,
}

/// A data connection the workbook refreshes from.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Connection {
    pub name: String,
    /// "odbc", "oledb", "web", "text", "power query", …
    pub kind: String,
    /// Connection string or URL, with passwords removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// SQL, table name or query run on the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub refresh_on_open: bool,
}

/// An image file from the source.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaFile {
    /// Where it's saved, relative to the extraction folder: `media/image1.png`.
    pub path: String,
    pub bytes: u64,
    /// The file itself, until it's written out.
    #[serde(skip)]
    pub data: Vec<u8>,
}

/// Something drawn over the grid.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Shape {
    /// "picture", "shape", "text box", "button", "checkbox", "dropdown", …
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Cells it covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Rect>,
    /// Text shown on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Alt text (descriptions of pictures).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Macro run when it's clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_click: Option<String>,
    /// Cell a form control reads and writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_cell: Option<String>,
    /// A picture's image file ([`MediaFile::path`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Script {
    /// "vba" | "apps_script" | "power_query"
    pub kind: String,
    pub name: String,
    pub source: String,
}

impl Script {
    /// Whether the module holds any code. Excel gives every sheet and the
    /// workbook a module, and most stay `Attribute …` / `Option …` lines only.
    pub fn has_code(&self) -> bool {
        self.source.lines().map(str::trim).any(|l| {
            let lower = l.to_ascii_lowercase();
            !(l.is_empty() || l.starts_with('\'') || lower.starts_with("attribute ") || lower.starts_with("option ") || lower.starts_with("rem "))
        })
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Make the stored form independent of fetch order (parallel chunks arrive in
/// any order): renumber styles and validations by first use in row-major cell
/// order, and sort per-sheet lists.
pub fn canonicalize(wb: &mut Workbook) {
    fn remap<T: Clone>(items: &mut Vec<T>, ids: Vec<Option<u32>>) -> Vec<Option<u32>> {
        let mut map: Vec<Option<u32>> = vec![None; items.len()];
        let mut order: Vec<usize> = Vec::new();
        let out = ids
            .into_iter()
            .map(|id| {
                id.map(|i| {
                    let i = i as usize;
                    *map[i].get_or_insert_with(|| {
                        order.push(i);
                        (order.len() - 1) as u32
                    })
                })
            })
            .collect();
        *items = order.iter().map(|&i| items[i].clone()).collect();
        out
    }
    for sh in &mut wb.sheets {
        sh.cells.sort_by_key(|c| (c.r, c.c));
        sh.pivots.sort_by_key(|p| p.anchor);
    }
    let s_ids: Vec<Option<u32>> = wb.sheets.iter().flat_map(|sh| sh.cells.iter().map(|c| c.s)).collect();
    let d_ids: Vec<Option<u32>> = wb.sheets.iter().flat_map(|sh| sh.cells.iter().map(|c| c.dv)).collect();
    let s_new = remap(&mut wb.styles, s_ids);
    let d_new = remap(&mut wb.validations, d_ids);
    let mut i = 0;
    for sh in &mut wb.sheets {
        for c in &mut sh.cells {
            c.s = s_new[i];
            c.dv = d_new[i];
            i += 1;
        }
    }
}

/// Dedup table used by backends while building `styles`/`validations`.
#[derive(Default)]
pub struct Interner<T: std::hash::Hash + Eq + Clone> {
    pub items: Vec<T>,
    map: std::collections::HashMap<T, u32>,
}

impl<T: std::hash::Hash + Eq + Clone> Interner<T> {
    pub fn intern(&mut self, t: T) -> u32 {
        if let Some(&i) = self.map.get(&t) {
            return i;
        }
        let i = self.items.len() as u32;
        self.items.push(t.clone());
        self.map.insert(t, i);
        i
    }
}

/// Excel/Sheets serial date → ISO date (time appended when present).
pub fn serial_to_iso(serial: f64) -> String {
    let days = serial.floor() as i64;
    // 1899-12-30 is serial 0 in both Sheets and (post-1900-leap-bug) Excel.
    let z = days - 25569 + 719468; // days since 0000-03-01, via unix epoch offset
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let secs = ((serial - serial.floor()) * 86400.0).round() as i64;
    if secs == 0 {
        format!("{y:04}-{m:02}-{d:02}")
    } else {
        format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", secs / 3600, (secs / 60) % 60)
    }
}

/// ISO 8601 date or date-time text ("2024-06-01", "2024-05-31T20:00:00.000Z") →
/// serial. A zone suffix is ignored and the clock time kept as written, as Excel
/// and openpyxl read it. None for anything else, including dates that don't exist.
pub fn iso_to_serial(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s.get(r).filter(|x| x.bytes().all(|c| c.is_ascii_digit()))?.parse::<i64>().ok();
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days since 0000-03-01, then shifted to serial 0 = 1899-12-30 (see serial_to_iso).
    let (y_mar, m_mar) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y_mar.div_euclid(400);
    let yoe = y_mar - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m_mar + 2) / 5 + d - 1;
    let date = (era * 146097 + doe - 719468 + 25569) as f64;
    if serial_to_iso(date) != s[..10] {
        return None; // e.g. 2024-02-31
    }
    let rest = &s[10..];
    if rest.is_empty() {
        return Some(date);
    }
    let time = rest.strip_prefix(['T', ' '])?.trim_end_matches('Z');
    let time = match time.rfind(['+', '-']) {
        Some(i) if i >= 5 => &time[..i], // "+02:00" / "-0400"
        _ => time,
    };
    let mut hms = time.splitn(3, ':');
    let h: f64 = hms.next()?.parse().ok()?;
    let min: f64 = hms.next()?.parse().ok()?;
    let sec: f64 = hms.next().map_or(Some(0.0), |x| x.parse().ok())?;
    if !(0.0..24.0).contains(&h) || !(0.0..60.0).contains(&min) || !(0.0..61.0).contains(&sec) {
        return None;
    }
    Some(date + (h * 3600.0 + min * 60.0 + sec) / 86400.0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn serial_dates() {
        assert_eq!(super::serial_to_iso(45000.0), "2023-03-15");
        assert_eq!(super::serial_to_iso(1.0), "1899-12-31");
        assert_eq!(super::serial_to_iso(45000.5), "2023-03-15 12:00");
    }

    #[test]
    fn iso_dates() {
        use super::{iso_to_serial, serial_to_iso};
        assert_eq!(iso_to_serial("2023-03-15"), Some(45000.0));
        assert_eq!(iso_to_serial("2023-03-15T12:00:00"), Some(45000.5));
        assert_eq!(iso_to_serial("2023-03-15 12:00"), Some(45000.5));
        let shown = |s: &str| iso_to_serial(s).map(serial_to_iso);
        assert_eq!(shown("2024-05-31T20:00:00.000Z").as_deref(), Some("2024-05-31 20:00"));
        assert_eq!(shown("2024-05-31T20:00:00+02:00").as_deref(), Some("2024-05-31 20:00"));
        assert_eq!(shown("2024-02-29").as_deref(), Some("2024-02-29"));
        assert_eq!(shown("1999-12-31").as_deref(), Some("1999-12-31"));
        for bad in ["2024-02-30", "2023-13-01", "2024-06-00", "2024-6-1", "2024-06-01x", "2024-06-01 nan:00", "06/01/2024", "02134", ""] {
            assert_eq!(iso_to_serial(bad), None, "{bad}");
        }
    }
}
