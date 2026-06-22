//! Schema-aware SQL completion.
//!
//! `CompletionEngine` keeps an in-memory index (per connection: relations and
//! their columns) that is fed from the same DB events that drive the schema
//! explorer (see `apply_db_event`). The free functions in this module are pure
//! analysis helpers (prefix/qualifier extraction, clause-context detection and
//! basic alias resolution) so they can be unit-tested without a terminal or DB.

use std::collections::{HashMap, HashSet};

use unicode_segmentation::UnicodeSegmentation;

use crate::explorer::SchemaNode;

/// Minimum identifier length before completion auto-triggers while typing.
pub const AUTO_MIN_PREFIX: usize = 2;

/// SQL keywords offered as completion candidates in column/expression context.
const KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "FULL", "CROSS", "ON",
    "GROUP", "ORDER", "BY", "HAVING", "LIMIT", "OFFSET", "DISTINCT", "AS", "AND", "OR", "NOT",
    "NULL", "IS", "IN", "LIKE", "BETWEEN", "UNION", "INSERT", "UPDATE", "DELETE", "SET", "VALUES",
    "INTO", "COUNT", "SUM", "AVG", "MIN", "MAX",
];

/// What kind of object a candidate refers to (drives the popup icon/color).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
    Relation,
    Column,
    Keyword,
}

/// A single completion candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub text: String,
    pub kind: CompletionKind,
}

/// Clause context of the cursor, deciding which candidates are relevant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnalysisContext {
    /// After `FROM`/`JOIN`/`INTO`/`UPDATE` → tables and views.
    Relation,
    /// Immediately after `qualifier.` → columns of that relation only.
    QualifiedColumn(String),
    /// `SELECT`/`WHERE`/… or default → columns of in-scope relations + keywords.
    Column,
}

/// Result of analyzing the cursor position within the active statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    /// Identifier characters immediately before the cursor (the typed prefix).
    pub prefix: String,
    /// Grapheme column on the cursor line where the prefix starts (insert anchor).
    pub anchor_col: usize,
    pub context: AnalysisContext,
    /// alias/table (lowercased) → table name (original case).
    pub aliases: HashMap<String, String>,
    /// Distinct table names referenced by the statement's FROM/JOIN clauses.
    pub scope_tables: Vec<String>,
}

// ---------------------------------------------------------------------------
// Index
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Relation {
    name: String,
    schema: String,
    columns: Vec<String>,
    loaded: bool,
}

#[derive(Debug, Default)]
struct ConnSchema {
    /// lowercased relation name → relation.
    relations: HashMap<String, Relation>,
}

/// Per-connection schema index used to compute completion candidates.
#[derive(Debug, Default)]
pub struct CompletionEngine {
    connections: HashMap<String, ConnSchema>,
}

impl CompletionEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace the relation set for a connection from a freshly loaded schema
    /// tree, preserving any columns already loaded for relations that still exist.
    pub fn set_schema(&mut self, conn: &str, nodes: &[SchemaNode]) {
        let entry = self.connections.entry(conn.to_string()).or_default();
        let mut found: Vec<(String, String)> = Vec::new();
        collect_relations(nodes, &mut found);
        let mut new_map: HashMap<String, Relation> = HashMap::new();
        for (schema, name) in found {
            let key = name.to_lowercase();
            let (columns, loaded) = entry
                .relations
                .get(&key)
                .map(|r| (r.columns.clone(), r.loaded))
                .unwrap_or((Vec::new(), false));
            new_map.insert(key, Relation { name, schema, columns, loaded });
        }
        entry.relations = new_map;
    }

    /// Record the columns of a relation (marks it loaded even if empty).
    pub fn set_columns(&mut self, conn: &str, schema: &str, table: &str, columns: Vec<String>) {
        let entry = self.connections.entry(conn.to_string()).or_default();
        let rel = entry.relations.entry(table.to_lowercase()).or_insert_with(|| Relation {
            name: table.to_string(),
            schema: schema.to_string(),
            columns: Vec::new(),
            loaded: false,
        });
        if rel.schema.is_empty() {
            rel.schema = schema.to_string();
        }
        rel.columns = columns;
        rel.loaded = true;
    }

    fn conn(&self, conn: &str) -> Option<&ConnSchema> {
        self.connections.get(conn)
    }

    /// If a relation exists but its columns are not yet loaded, return the
    /// `(schema, table)` needed to request them.
    pub fn needs_columns(&self, conn: &str, name: &str) -> Option<(String, String)> {
        let rel = self.conn(conn)?.relations.get(&name.to_lowercase())?;
        if rel.loaded { None } else { Some((rel.schema.clone(), rel.name.clone())) }
    }

    /// Compute candidates for the given context, filtered by `prefix`.
    pub fn candidates(
        &self,
        conn: &str,
        context: &AnalysisContext,
        prefix: &str,
        aliases: &HashMap<String, String>,
        scope_tables: &[String],
    ) -> Vec<Candidate> {
        let Some(schema) = self.conn(conn) else { return Vec::new() };
        let pl = prefix.to_lowercase();
        match context {
            AnalysisContext::Relation => {
                let mut out: Vec<Candidate> = schema
                    .relations
                    .values()
                    .filter(|r| r.name.to_lowercase().starts_with(&pl))
                    .map(|r| Candidate { text: r.name.clone(), kind: CompletionKind::Relation })
                    .collect();
                out.sort_by(|a, b| a.text.cmp(&b.text));
                out.dedup_by(|a, b| a.text == b.text);
                out
            },
            AnalysisContext::QualifiedColumn(q) => {
                let key = aliases
                    .get(&q.to_lowercase())
                    .map(|t| t.to_lowercase())
                    .unwrap_or_else(|| q.to_lowercase());
                match schema.relations.get(&key) {
                    Some(rel) => column_candidates(&[rel], &pl),
                    None => Vec::new(), // fail closed on unknown qualifier
                }
            },
            AnalysisContext::Column => {
                let relations: Vec<&Relation> = if scope_tables.is_empty() {
                    schema.relations.values().collect()
                } else {
                    scope_tables
                        .iter()
                        .filter_map(|t| schema.relations.get(&t.to_lowercase()))
                        .collect()
                };
                let mut out = column_candidates(&relations, &pl);
                for kw in KEYWORDS {
                    if kw.to_lowercase().starts_with(&pl) {
                        out.push(Candidate {
                            text: (*kw).to_string(),
                            kind: CompletionKind::Keyword,
                        });
                    }
                }
                out
            },
        }
    }
}

fn column_candidates(relations: &[&Relation], pl: &str) -> Vec<Candidate> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<Candidate> = Vec::new();
    for rel in relations {
        for col in &rel.columns {
            let lc = col.to_lowercase();
            if lc.starts_with(pl) && seen.insert(lc) {
                out.push(Candidate { text: col.clone(), kind: CompletionKind::Column });
            }
        }
    }
    out.sort_by(|a, b| a.text.cmp(&b.text));
    out
}

fn collect_relations(nodes: &[SchemaNode], out: &mut Vec<(String, String)>) {
    for node in nodes {
        match node {
            SchemaNode::Table { schema, name, children, .. } => {
                out.push((schema.clone(), name.clone()));
                collect_relations(children, out);
            },
            SchemaNode::View { schema, name } => out.push((schema.clone(), name.clone())),
            SchemaNode::Schema { children, .. }
            | SchemaNode::Database { children, .. }
            | SchemaNode::ObjectFolder { children, .. } => collect_relations(children, out),
            _ => {},
        }
    }
}

// ---------------------------------------------------------------------------
// Analysis (pure)
// ---------------------------------------------------------------------------

/// Analyze the cursor position: prefix, anchor, clause context and aliases.
///
/// `line`/`cursor_col` locate the cursor on its (grapheme) line; `stmt` is the
/// active statement text and `cursor_in_stmt` the cursor's byte offset within it.
pub fn analyze(line: &str, cursor_col: usize, stmt: &str, cursor_in_stmt: usize) -> Analysis {
    let (prefix, anchor_col) = current_prefix(line, cursor_col);
    let qualifier = qualifier_before(line, anchor_col);
    let aliases = parse_aliases(stmt);

    let mut seen: HashSet<String> = HashSet::new();
    let mut scope_tables: Vec<String> = Vec::new();
    for table in aliases.values() {
        if seen.insert(table.to_lowercase()) {
            scope_tables.push(table.clone());
        }
    }

    let before = stmt.get(..cursor_in_stmt.min(stmt.len())).unwrap_or(stmt);
    let context = match qualifier {
        Some(q) => AnalysisContext::QualifiedColumn(q),
        None => match last_clause(before) {
            ClauseKind::Relation => AnalysisContext::Relation,
            ClauseKind::Column => AnalysisContext::Column,
        },
    };

    Analysis { prefix, anchor_col, context, aliases, scope_tables }
}

fn is_ident_grapheme(g: &str) -> bool {
    !g.is_empty() && g.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// The identifier ending at `cursor_col` and the column where it starts.
pub fn current_prefix(line: &str, cursor_col: usize) -> (String, usize) {
    let graphemes: Vec<&str> = line.graphemes(true).collect();
    let end = cursor_col.min(graphemes.len());
    let mut start = end;
    while start > 0 && is_ident_grapheme(graphemes[start - 1]) {
        start -= 1;
    }
    (graphemes[start..end].concat(), start)
}

/// If the token at `anchor_col` is preceded by `qualifier.`, return the qualifier.
pub fn qualifier_before(line: &str, anchor_col: usize) -> Option<String> {
    if anchor_col == 0 {
        return None;
    }
    let graphemes: Vec<&str> = line.graphemes(true).collect();
    if graphemes.get(anchor_col - 1).copied() != Some(".") {
        return None;
    }
    let mut start = anchor_col - 1;
    while start > 0 && is_ident_grapheme(graphemes[start - 1]) {
        start -= 1;
    }
    let q = graphemes[start..anchor_col - 1].concat();
    if q.is_empty() { None } else { Some(q) }
}

enum ClauseKind {
    Relation,
    Column,
}

fn last_clause(before: &str) -> ClauseKind {
    let mut kind = ClauseKind::Column;
    for tok in tokenize(before) {
        if let Tok::Word(w) = tok {
            match w.to_lowercase().as_str() {
                "from" | "join" | "into" | "update" => kind = ClauseKind::Relation,
                "select" | "where" | "on" | "having" | "set" | "group" | "order" | "by" | "and"
                | "or" => kind = ClauseKind::Column,
                _ => {},
            }
        }
    }
    kind
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Word(String),
    Dot,
    Comma,
    Other,
}

fn tokenize(s: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            cur.push(ch);
        } else {
            if !cur.is_empty() {
                out.push(Tok::Word(std::mem::take(&mut cur)));
            }
            match ch {
                '.' => out.push(Tok::Dot),
                ',' => out.push(Tok::Comma),
                c if c.is_whitespace() => {},
                _ => out.push(Tok::Other),
            }
        }
    }
    if !cur.is_empty() {
        out.push(Tok::Word(cur));
    }
    out
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "from"
            | "join"
            | "inner"
            | "left"
            | "right"
            | "outer"
            | "full"
            | "cross"
            | "on"
            | "using"
            | "where"
            | "group"
            | "order"
            | "by"
            | "having"
            | "limit"
            | "offset"
            | "union"
            | "all"
            | "as"
            | "and"
            | "or"
            | "not"
            | "select"
            | "set"
            | "values"
            | "into"
            | "update"
            | "delete"
            | "insert"
            | "distinct"
            | "between"
            | "like"
            | "in"
            | "is"
            | "null"
    )
}

/// Parse `FROM`/`JOIN` clauses into an alias/table → table map. Each referenced
/// table also maps to itself so unaliased tables resolve for qualified columns.
pub fn parse_aliases(stmt: &str) -> HashMap<String, String> {
    let toks = tokenize(stmt);
    let mut map: HashMap<String, String> = HashMap::new();
    let mut i = 0;
    while i < toks.len() {
        if let Tok::Word(w) = &toks[i] {
            let wl = w.to_lowercase();
            if wl == "from" || wl == "join" {
                i += 1;
                loop {
                    if !parse_table_ref(&toks, &mut i, &mut map) {
                        break;
                    }
                    if wl == "from" && toks.get(i) == Some(&Tok::Comma) {
                        i += 1;
                        continue;
                    }
                    break;
                }
                continue;
            }
        }
        i += 1;
    }
    map
}

fn parse_table_ref(toks: &[Tok], i: &mut usize, map: &mut HashMap<String, String>) -> bool {
    let Some(Tok::Word(first)) = toks.get(*i) else { return false };
    let mut table = first.clone();
    *i += 1;
    // Resolve dotted forms: schema.table or db.schema.table → last segment.
    while toks.get(*i) == Some(&Tok::Dot) {
        if let Some(Tok::Word(seg)) = toks.get(*i + 1) {
            table = seg.clone();
            *i += 2;
        } else {
            break;
        }
    }
    map.insert(table.to_lowercase(), table.clone());

    if let Some(Tok::Word(next)) = toks.get(*i) {
        let nl = next.to_lowercase();
        if nl == "as" {
            if let Some(Tok::Word(alias)) = toks.get(*i + 1) {
                map.insert(alias.to_lowercase(), table.clone());
                *i += 2;
            } else {
                *i += 1;
            }
        } else if !is_keyword(&nl) {
            map.insert(nl, table.clone());
            *i += 1;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_nodes() -> Vec<SchemaNode> {
        vec![SchemaNode::Schema {
            name: "public".into(),
            expanded: false,
            children: vec![
                SchemaNode::Table {
                    schema: "public".into(),
                    name: "users".into(),
                    expanded: false,
                    loaded: false,
                    children: vec![],
                },
                SchemaNode::Table {
                    schema: "public".into(),
                    name: "orders".into(),
                    expanded: false,
                    loaded: false,
                    children: vec![],
                },
                SchemaNode::View { schema: "public".into(), name: "active_users".into() },
            ],
        }]
    }

    fn engine() -> CompletionEngine {
        let mut e = CompletionEngine::new();
        e.set_schema("conn", &fake_nodes());
        e
    }

    #[test]
    fn index_builds_from_source() {
        let e = engine();
        let names: Vec<String> = e
            .candidates("conn", &AnalysisContext::Relation, "", &HashMap::new(), &[])
            .into_iter()
            .map(|c| c.text)
            .collect();
        assert_eq!(names, vec!["active_users", "orders", "users"]);
    }

    #[test]
    fn relation_prefix_filter() {
        let e = engine();
        let names: Vec<String> = e
            .candidates("conn", &AnalysisContext::Relation, "us", &HashMap::new(), &[])
            .into_iter()
            .map(|c| c.text)
            .collect();
        assert_eq!(names, vec!["users"]);
    }

    #[test]
    fn columns_inserted_and_looked_up() {
        let mut e = engine();
        assert_eq!(e.needs_columns("conn", "users"), Some(("public".into(), "users".into())));
        e.set_columns("conn", "public", "users", vec!["id".into(), "email".into(), "name".into()]);
        assert_eq!(e.needs_columns("conn", "users"), None);

        let mut aliases = HashMap::new();
        aliases.insert("u".to_string(), "users".to_string());
        let cols: Vec<String> = e
            .candidates("conn", &AnalysisContext::QualifiedColumn("u".into()), "", &aliases, &[])
            .into_iter()
            .map(|c| c.text)
            .collect();
        assert_eq!(cols, vec!["email", "id", "name"]);
    }

    #[test]
    fn qualified_unknown_alias_is_empty() {
        let mut e = engine();
        e.set_columns("conn", "public", "users", vec!["id".into()]);
        let out = e.candidates(
            "conn",
            &AnalysisContext::QualifiedColumn("zzz".into()),
            "",
            &HashMap::new(),
            &[],
        );
        assert!(out.is_empty());
    }

    #[test]
    fn column_context_includes_keywords() {
        let mut e = engine();
        e.set_columns("conn", "public", "users", vec!["id".into(), "email".into()]);
        let out = e.candidates(
            "conn",
            &AnalysisContext::Column,
            "",
            &HashMap::new(),
            &["users".to_string()],
        );
        assert!(out.iter().any(|c| c.text == "email" && c.kind == CompletionKind::Column));
        assert!(out.iter().any(|c| c.kind == CompletionKind::Keyword));
    }

    #[test]
    fn analyze_from_yields_relation_context() {
        let stmt = "SELECT * FROM us";
        let a = analyze(stmt, stmt.len(), stmt, stmt.len());
        assert_eq!(a.context, AnalysisContext::Relation);
        assert_eq!(a.prefix, "us");
        assert_eq!(a.anchor_col, 14);
    }

    #[test]
    fn analyze_select_yields_column_context() {
        let stmt = "SELECT na";
        let a = analyze(stmt, stmt.len(), stmt, stmt.len());
        assert_eq!(a.context, AnalysisContext::Column);
        assert_eq!(a.prefix, "na");
    }

    #[test]
    fn analyze_dot_yields_qualified_context() {
        let stmt = "SELECT u. FROM users u";
        let line = "SELECT u.";
        let a = analyze(line, line.len(), stmt, 9);
        assert_eq!(a.context, AnalysisContext::QualifiedColumn("u".into()));
        assert_eq!(a.prefix, "");
    }

    #[test]
    fn aliases_parsed_with_and_without_as() {
        let map = parse_aliases("SELECT * FROM users AS u JOIN orders o ON u.id = o.user_id");
        assert_eq!(map.get("u"), Some(&"users".to_string()));
        assert_eq!(map.get("o"), Some(&"orders".to_string()));
        assert_eq!(map.get("users"), Some(&"users".to_string()));
    }

    #[test]
    fn aliases_handle_schema_qualified() {
        let map = parse_aliases("SELECT * FROM public.users u");
        assert_eq!(map.get("u"), Some(&"users".to_string()));
        assert_eq!(map.get("users"), Some(&"users".to_string()));
    }
}
