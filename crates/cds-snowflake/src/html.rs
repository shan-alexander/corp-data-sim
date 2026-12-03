use datafusion::arrow::array::Array;

use cds_world::catalog::{
    Catalog, DEV_MART_DATABASE, Database, INGEST_DATABASE, PROD_MART_DATABASE,
};

/// The Snowflake workbench: explorer, SQL tab, and results.
pub fn workbench(
    run: &str,
    catalog: &Catalog,
    sql: &str,
    note: &str,
    results_html: &str,
) -> String {
    let results = if results_html.is_empty() {
        r#"<p class="muted">Run a statement to see rows here.</p>"#.to_string()
    } else {
        results_html.to_string()
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Snowflake</title>
  <style>
    {css}
  </style>
</head>
<body>
  <header>
    <div>
      <div class="mark">Harborline</div>
      <h1>Snowflake</h1>
    </div>
    <div class="run">{run}</div>
    <button type="button" id="toggle-explorer" aria-expanded="true" aria-controls="explorer">Hide databases</button>
  </header>
  <div class="workspace">
    <aside id="explorer" aria-label="Databases">
      <div class="explorer-label">Databases</div>
      {tree}
    </aside>
    <div id="split-x" class="split-x" role="separator" aria-orientation="vertical" aria-label="Resize databases"></div>
    <div class="stage">
      <section class="editor" id="editor">
        <div class="tabs" id="tabs" role="tablist">
          <div class="tab active" id="tab-sql" role="tab" aria-selected="true" data-key="sql" tabindex="0">SQL</div>
        </div>
        <div class="tab-body" id="tab-body">
          <div class="pane active" id="pane-sql" data-key="sql">
            <form id="sql-form" method="post" action="/worksheet">
              <textarea id="sql" name="sql" spellcheck="false" aria-label="SQL">{sql}</textarea>
              <div class="editor-bar">
                <button type="submit">Run</button>
                <span class="muted">{note}</span>
              </div>
            </form>
          </div>
        </div>
      </section>
      <div id="split-y" class="split-y" role="separator" aria-orientation="horizontal" aria-label="Resize results"></div>
      <section class="results" id="results" aria-label="Results">
        <div class="results-head">Results</div>
        <div id="results-body">{results}</div>
      </section>
    </div>
  </div>
  <div id="tip" class="tip" hidden></div>
  <script>
    {script}
  </script>
</body>
</html>"#,
        css = CSS,
        script = SCRIPT,
        run = escape(run),
        tree = tree(catalog),
        sql = escape(sql),
        note = escape(note),
        results = results,
    )
}

pub fn preview_body(database: &str, schema: &str, table: &str, table_html: &str) -> String {
    format!(
        r#"<p class="muted">{}.{}.{} · first 200 rows</p>{table_html}"#,
        escape(database),
        escape(schema),
        escape(table),
    )
}

pub fn fallback(title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title}</title>
  <style>
    body {{ margin: 0; font: 15px/1.45 "Segoe UI", sans-serif; color: #1b2430; background: #f3f5f7; }}
    header {{ background: #10283f; color: white; padding: 16px 28px; }}
    header a {{ color: white; }}
    main {{ padding: 24px 28px 48px; }}
    table {{ border-collapse: collapse; font-family: ui-monospace, Consolas, monospace; font-size: 13px; }}
    th, td {{ text-align: left; padding: 6px 8px; border-bottom: 1px solid #d5dbe3; }}
    .error {{ border-left: 4px solid #8a3b2c; padding: 8px 12px; background: #fbf4f2; white-space: pre-wrap; }}
    .muted {{ color: #5c6b7a; }}
  </style>
</head>
<body>
  <header><a href="/">Snowflake</a></header>
  <main><h1>{title}</h1>{body}</main>
</body>
</html>"#,
        title = escape(title),
    )
}

pub fn result_table(
    columns: &[String],
    rows: &[Vec<String>],
    cap: usize,
    truncated: bool,
) -> String {
    let mut head = String::new();
    for column in columns {
        head.push_str(&format!("<th>{}</th>", escape(column)));
    }
    let mut body = String::new();
    for row in rows {
        body.push_str("<tr>");
        for cell in row {
            let shown = if cell.is_empty() {
                r#"<span class="muted">null</span>"#.to_string()
            } else {
                escape(cell)
            };
            body.push_str(&format!("<td>{shown}</td>"));
        }
        body.push_str("</tr>");
    }
    let note = if truncated {
        format!(r#"<p class="muted">Showing the first {cap} rows.</p>"#)
    } else {
        String::new()
    };
    format!(
        r#"{note}<div class="grid"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>"#
    )
}

pub fn message(text: &str) -> String {
    format!(r#"<p class="muted">{}</p>"#, escape(text))
}

pub fn error_block(text: &str) -> String {
    format!(r#"<div class="error">{}</div>"#, escape(text))
}

pub fn erasure_banner() -> &'static str {
    r#"<p class="erasure">Cuby counted 33 DELETED rows. The trophy waits in the Developer IDE.</p>"#
}

pub fn cells(columns: &[std::sync::Arc<dyn Array>], width: usize) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    if columns.is_empty() {
        return rows;
    }
    let height = columns[0].len();
    for row in 0..height.min(width) {
        let mut line = Vec::with_capacity(columns.len());
        for column in columns {
            line.push(cell(column.as_ref(), row));
        }
        rows.push(line);
    }
    rows
}

fn tree(catalog: &Catalog) -> String {
    let mut html = String::from(r#"<ul class="tree">"#);
    for database in &catalog.databases {
        html.push_str("<li><details><summary data-tip=\"");
        html.push_str(&escape(blurb(&database.name)));
        html.push_str("\"><span>");
        html.push_str(&escape(&database.name));
        html.push_str("</span></summary>");
        html.push_str(&schemas(database));
        html.push_str("</details></li>");
    }
    html.push_str("</ul>");
    html
}

fn schemas(database: &Database) -> String {
    let mut html = String::from("<ul>");
    for schema in &database.schemas {
        html.push_str("<li><details><summary>");
        html.push_str(&escape(&schema.name));
        html.push_str("</summary>");
        if schema.tables.is_empty() {
            html.push_str(r#"<p class="empty">No tables yet.</p>"#);
        } else {
            html.push_str("<ul>");
            for table in &schema.tables {
                html.push_str(&format!(
                    r#"<li><a class="table" href="/preview/{db}/{schema}/{table}" data-database="{db}" data-schema="{schema}" data-table="{table}">{table}</a></li>"#,
                    db = escape(&database.name),
                    schema = escape(&schema.name),
                    table = escape(&table.name),
                ));
            }
            html.push_str("</ul>");
        }
        html.push_str("</details></li>");
    }
    html.push_str("</ul>");
    html
}

fn cell(array: &dyn Array, row: usize) -> String {
    if array.is_null(row) {
        return String::new();
    }
    use datafusion::arrow::array::{
        BooleanArray, Int32Array, Int64Array, StringArray, StringViewArray, UInt32Array,
        UInt64Array,
    };
    if let Some(values) = array.as_any().downcast_ref::<StringArray>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<StringViewArray>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<Int64Array>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<Int32Array>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<UInt64Array>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<UInt32Array>() {
        return values.value(row).to_string();
    }
    if let Some(values) = array.as_any().downcast_ref::<BooleanArray>() {
        return values.value(row).to_string();
    }
    format!("{array:?}")
}

fn blurb(name: &str) -> &'static str {
    if name == INGEST_DATABASE {
        "Bronze extracts. Every lesson reads this database."
    } else if name == DEV_MART_DATABASE {
        "Mart for the develop branch."
    } else if name == PROD_MART_DATABASE {
        "Mart for main. The finished curriculum project lands here."
    } else if name.starts_with("hbl_lesson") && name.ends_with("_dev_mart") {
        "Lesson dev mart. A push from the feature branch publishes here."
    } else if name.starts_with("hbl_lesson") && name.ends_with("_prod_mart") {
        "Lesson prod mart. The dev to prod release publishes here."
    } else {
        "Database"
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CSS: &str = r#"
:root {
  color-scheme: light;
  --ink: #1b2430;
  --muted: #5c6b7a;
  --line: #d5dbe3;
  --paper: #e7edf2;
  --card: #ffffff;
  --header: #10283f;
  --accent: #1f7a6b;
  --warn: #8a3b2c;
  --hover: #e6eef3;
  --select: #d7ebe6;
}
* { box-sizing: border-box; }
html, body { height: 100%; }
body {
  margin: 0;
  font: 14px/1.45 "Segoe UI", sans-serif;
  color: var(--ink);
  background: var(--paper);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
body.dragging-x { cursor: col-resize; user-select: none; }
body.dragging-y { cursor: row-resize; user-select: none; }
header {
  background: var(--header);
  color: white;
  padding: 10px 16px;
  display: flex;
  align-items: center;
  gap: 16px;
  flex: 0 0 auto;
}
header .mark { font-size: 11px; letter-spacing: 0.08em; text-transform: uppercase; opacity: 0.75; }
header h1 { margin: 0; font-size: 18px; font-weight: 600; }
header .run {
  margin-left: auto;
  color: #c5d2df;
  font-family: ui-monospace, Consolas, monospace;
  font-size: 12px;
}
#toggle-explorer {
  background: transparent;
  color: white;
  border: 1px solid rgba(255,255,255,.35);
  border-radius: 6px;
  padding: 6px 10px;
  font: inherit;
  cursor: pointer;
}
#toggle-explorer:hover { background: rgba(255,255,255,.08); }
.workspace { flex: 1; display: flex; min-height: 0; }
#explorer {
  width: 15vw;
  min-width: 180px;
  max-width: 70vw;
  overflow: auto;
  background: var(--card);
  flex: 0 0 auto;
}
#explorer.collapsed {
  width: 0 !important;
  min-width: 0 !important;
  overflow: hidden;
}
.explorer-label {
  font-size: 11px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--muted);
  padding: 10px 12px 6px;
}
.tree, .tree ul { list-style: none; margin: 0; padding: 0 0 8px; }
.tree details > ul { padding-left: 12px; }
.tree summary, .tree a.table {
  display: block;
  padding: 3px 8px;
  border-radius: 4px;
  color: inherit;
  text-decoration: none;
  font-family: ui-monospace, Consolas, monospace;
  font-size: 12.5px;
  cursor: pointer;
}
.tree summary { list-style: none; }
.tree summary::-webkit-details-marker { display: none; }
.tree summary::before {
  content: "▸";
  display: inline-block;
  width: 1.1em;
  color: var(--muted);
}
.tree details[open] > summary::before { content: "▾"; }
.tree summary:hover, .tree a.table:hover { background: var(--hover); }
.tree a.table.active { background: var(--select); color: #145e52; }
.tree .empty { margin: 2px 8px 8px 22px; color: var(--muted); font-size: 12px; }
.split-x, .split-y { flex: 0 0 auto; background: var(--paper); }
.split-x { width: 6px; cursor: col-resize; }
.split-y { height: 6px; cursor: row-resize; }
.split-x:hover, .split-y:hover, .split-x.dragging, .split-y.dragging { background: var(--accent); }
.split-x.collapsed { display: none; }
.stage { flex: 1; display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.editor, .results {
  background: var(--card);
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.editor { flex: 1 1 58%; }
.results { flex: 1 1 42%; }
.tabs {
  display: flex;
  gap: 2px;
  overflow-x: auto;
  background: var(--paper);
  border-bottom: 1px solid var(--line);
  padding: 6px 8px 0;
  flex: 0 0 auto;
}
.tab {
  display: flex;
  align-items: center;
  gap: 6px;
  border-radius: 6px 6px 0 0;
  padding: 6px 10px;
  color: var(--muted);
  font: 12.5px ui-monospace, Consolas, monospace;
  cursor: pointer;
  white-space: nowrap;
}
.tab.active { background: var(--card); color: var(--ink); }
.tab-close {
  border: 0;
  background: transparent;
  color: var(--muted);
  cursor: pointer;
  padding: 0 2px;
  font-size: 14px;
  line-height: 1;
}
.tab-close:hover { color: var(--warn); }
.tab-body { flex: 1; min-height: 0; overflow: auto; }
.pane { display: none; height: 100%; }
.pane.active { display: flex; flex-direction: column; }
#sql-form { flex: 1; display: flex; flex-direction: column; min-height: 0; }
textarea {
  flex: 1;
  width: 100%;
  resize: none;
  border: 0;
  margin: 0;
  padding: 12px;
  font: 13px/1.45 ui-monospace, Consolas, monospace;
  color: var(--ink);
  min-height: 0;
}
textarea:focus { outline: none; }
.editor-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 12px;
  border-top: 1px solid var(--line);
}
button[type="submit"] {
  background: var(--accent);
  color: white;
  border: 0;
  border-radius: 6px;
  padding: 7px 14px;
  font: inherit;
  cursor: pointer;
}
button[type="submit"]:disabled { opacity: 0.6; cursor: wait; }
.results-head {
  padding: 8px 12px 0;
  font-size: 11px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--muted);
}
#results-body, .pane.preview { padding: 8px 12px 16px; }
.pane.preview.active { display: block; }
.muted { color: var(--muted); }
.grid { overflow: auto; }
table { width: max-content; min-width: 100%; border-collapse: collapse; font-size: 12.5px; }
th, td {
  text-align: left;
  padding: 6px 8px;
  border-bottom: 1px solid var(--line);
  vertical-align: top;
  font-family: ui-monospace, Consolas, monospace;
  white-space: nowrap;
}
th { color: var(--muted); font-weight: 600; position: sticky; top: 0; background: #f7f9fb; }
.error {
  border-left: 4px solid var(--warn);
  padding: 8px 12px;
  background: #fbf4f2;
  white-space: pre-wrap;
  font-family: ui-monospace, Consolas, monospace;
}
.erasure {
  border-left: 4px solid var(--accent);
  padding: 8px 12px;
  margin: 8px 0 0;
  background: #e7f6f2;
}
.tip {
  position: fixed;
  z-index: 20;
  max-width: 260px;
  background: var(--header);
  color: white;
  padding: 8px 10px;
  border-radius: 8px;
  font-size: 12.5px;
  line-height: 1.4;
  box-shadow: 0 8px 24px rgba(16, 40, 63, 0.28);
  pointer-events: none;
}
.tip::before {
  content: "";
  position: absolute;
  left: -6px;
  top: 12px;
  border: 6px solid transparent;
  border-right-color: var(--header);
  border-left: 0;
}
button:focus-visible, .tab:focus-visible, summary:focus-visible, a.table:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}
"#;

const SCRIPT: &str = r#"
(function () {
  var explorer = document.getElementById("explorer");
  var splitX = document.getElementById("split-x");
  var splitY = document.getElementById("split-y");
  var toggle = document.getElementById("toggle-explorer");
  var tip = document.getElementById("tip");
  var tabs = document.getElementById("tabs");
  var form = document.getElementById("sql-form");
  var results = document.getElementById("results-body");

  toggle.addEventListener("click", function () {
    var collapsed = explorer.classList.toggle("collapsed");
    splitX.classList.toggle("collapsed", collapsed);
    toggle.setAttribute("aria-expanded", collapsed ? "false" : "true");
    toggle.textContent = collapsed ? "Show databases" : "Hide databases";
  });

  function drag(splitter, onMove, bodyClass) {
    splitter.addEventListener("pointerdown", function (event) {
      if (splitter.classList.contains("collapsed")) return;
      event.preventDefault();
      splitter.classList.add("dragging");
      document.body.classList.add(bodyClass);
      splitter.setPointerCapture(event.pointerId);
      function move(e) { onMove(e); }
      function up() {
        splitter.classList.remove("dragging");
        document.body.classList.remove(bodyClass);
        splitter.removeEventListener("pointermove", move);
        splitter.removeEventListener("pointerup", up);
      }
      splitter.addEventListener("pointermove", move);
      splitter.addEventListener("pointerup", up);
    });
  }

  drag(splitX, function (event) {
    var max = Math.round(window.innerWidth * 0.5);
    var width = Math.min(max, Math.max(180, event.clientX));
    explorer.style.width = width + "px";
  }, "dragging-x");

  drag(splitY, function (event) {
    var stage = document.querySelector(".stage");
    var editor = document.getElementById("editor");
    var rect = stage.getBoundingClientRect();
    var y = event.clientY - rect.top;
    var height = Math.min(rect.height - 96, Math.max(140, y));
    editor.style.flex = "0 0 " + height + "px";
  }, "dragging-y");

  document.querySelectorAll("[data-tip]").forEach(function (node) {
    node.addEventListener("mouseenter", function () {
      tip.textContent = node.getAttribute("data-tip");
      tip.hidden = false;
      var rect = node.getBoundingClientRect();
      var left = rect.right + 10;
      var top = Math.max(8, rect.top - 4);
      tip.style.left = left + "px";
      tip.style.top = top + "px";
      var box = tip.getBoundingClientRect();
      if (box.right > window.innerWidth - 8) {
        tip.style.left = Math.max(8, rect.left - box.width - 10) + "px";
      }
      box = tip.getBoundingClientRect();
      if (box.bottom > window.innerHeight - 8) {
        tip.style.top = Math.max(8, window.innerHeight - box.height - 8) + "px";
      }
    });
    node.addEventListener("mouseleave", function () { tip.hidden = true; });
  });

  function activate(key) {
    document.querySelectorAll(".tab").forEach(function (tab) {
      var on = tab.getAttribute("data-key") === key;
      tab.classList.toggle("active", on);
      tab.setAttribute("aria-selected", on ? "true" : "false");
    });
    document.querySelectorAll(".pane").forEach(function (pane) {
      pane.classList.toggle("active", pane.getAttribute("data-key") === key);
    });
    document.querySelectorAll("a.table").forEach(function (link) {
      var linkKey = link.getAttribute("data-database") + "." + link.getAttribute("data-schema") + "." + link.getAttribute("data-table");
      link.classList.toggle("active", linkKey === key);
    });
  }

  function openPreview(anchor) {
    var db = anchor.getAttribute("data-database");
    var schema = anchor.getAttribute("data-schema");
    var table = anchor.getAttribute("data-table");
    var key = db + "." + schema + "." + table;
    var existing = document.querySelector('.tab[data-key="' + CSS.escape(key) + '"]');
    if (existing) {
      activate(key);
      return;
    }
    var tab = document.createElement("div");
    tab.className = "tab";
    tab.setAttribute("role", "tab");
    tab.setAttribute("data-key", key);
    tab.tabIndex = 0;
    var label = document.createElement("span");
    label.textContent = schema + "." + table;
    label.title = key;
    var close = document.createElement("button");
    close.type = "button";
    close.className = "tab-close";
    close.setAttribute("aria-label", "Close " + table);
    close.textContent = "×";
    tab.appendChild(label);
    tab.appendChild(close);
    tabs.appendChild(tab);

    var pane = document.createElement("div");
    pane.className = "pane preview";
    pane.setAttribute("data-key", key);
    pane.innerHTML = '<p class="muted">Loading…</p>';
    document.getElementById("tab-body").appendChild(pane);
    activate(key);

    fetch(anchor.getAttribute("href"), { headers: { "X-Workbench": "fragment" } })
      .then(function (response) { return response.text(); })
      .then(function (html) { pane.innerHTML = html; })
      .catch(function () {
        pane.innerHTML = '<div class="error">The preview request failed.</div>';
      });
  }

  explorer.addEventListener("click", function (event) {
    var link = event.target.closest("a.table");
    if (!link) return;
    event.preventDefault();
    openPreview(link);
  });

  tabs.addEventListener("click", function (event) {
    var close = event.target.closest(".tab-close");
    if (close) {
      var tab = close.closest(".tab");
      var key = tab.getAttribute("data-key");
      var wasActive = tab.classList.contains("active");
      tab.remove();
      var pane = document.querySelector('.pane[data-key="' + CSS.escape(key) + '"]');
      if (pane) pane.remove();
      if (wasActive) activate("sql");
      return;
    }
    var tab = event.target.closest(".tab");
    if (tab) activate(tab.getAttribute("data-key"));
  });

  form.addEventListener("submit", function (event) {
    event.preventDefault();
    var button = form.querySelector("button");
    button.disabled = true;
    results.innerHTML = '<p class="muted">Running…</p>';
    fetch("/worksheet", {
      method: "POST",
      headers: {
        "Content-Type": "application/x-www-form-urlencoded",
        "X-Workbench": "fragment"
      },
      body: new URLSearchParams({ sql: document.getElementById("sql").value })
    }).then(function (response) {
      return response.text();
    }).then(function (html) {
      results.innerHTML = html;
    }).catch(function () {
      results.innerHTML = '<div class="error">The worksheet request failed.</div>';
    }).then(function () {
      button.disabled = false;
    });
  });
})();
"#;
