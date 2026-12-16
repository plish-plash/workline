//! Reads workline's store, `items/<project>/<project>-<n>.md`. The format and the rules for what is waiting or
//! unblocked are the `workline` script's (`parse`, `is_waiting`, `resolution`); keep the two in step.

use std::{
    collections::{BTreeMap, HashMap},
    env, fs, io,
    path::{Path, PathBuf},
};

/// An item, as its file has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub project: String,
    pub kind: String,
    pub status: String,
    pub title: String,
    /// The project that requested it.
    pub from: String,
    pub unblocks: Vec<String>,
    pub blocked_by: Vec<String>,
    pub created: String,
    pub closed: String,
    /// Markdown.
    pub body: String,
}

impl Item {
    fn parse(text: &str) -> Result<Item, String> {
        let text = text.replace("\r\n", "\n");
        let rest = text.strip_prefix("---\n").ok_or("no front matter")?;
        let (head, body) = rest.split_once("\n---\n").unwrap_or((rest, ""));
        let fields: HashMap<&str, &str> = head
            .lines()
            .map(|line| {
                let (key, value) = line.split_once(':').unwrap_or((line, ""));
                (key.trim(), value.trim())
            })
            .collect();
        let text = |key: &str| fields.get(key).copied().unwrap_or_default().to_string();
        let list = |key: &str| {
            let ids = text(key);
            let ids = ids.split(',').map(str::trim).filter(|id| !id.is_empty());
            ids.map(String::from).collect()
        };
        let item = Item {
            id: text("id"),
            project: text("project"),
            kind: text("kind"),
            status: text("status"),
            title: text("title"),
            from: text("from"),
            unblocks: list("unblocks"),
            blocked_by: list("blocked_by"),
            created: text("created"),
            closed: text("closed"),
            body: body.trim().to_string(),
        };
        for (key, value) in [("id", &item.id), ("project", &item.project), ("status", &item.status)] {
            if value.is_empty() {
                return Err(format!("no {key}"));
            }
        }
        Ok(item)
    }
    pub fn is_open(&self) -> bool {
        self.status == "open"
    }
    /// Orders items by project, then by number, so that `silica-9` comes before `silica-10`.
    pub fn order(&self) -> (&str, u64) {
        let number = self.id.rsplit_once('-').and_then(|(_, number)| number.parse().ok());
        (&self.project, number.unwrap_or(u64::MAX))
    }
    /// The section added when the item was closed, for its dependents to read. Empty if there is none.
    pub fn resolution(&self) -> &str {
        ["## Resolution", "## Dropped", "## Promoted"]
            .iter()
            .find_map(|heading| self.body.rfind(heading))
            .and_then(|start| self.body[start..].split_once('\n'))
            .map_or("", |(_, text)| text.trim())
    }
}

/// Every item, read at once.
#[derive(Debug, Default)]
pub struct Store {
    /// In [order](Item::order).
    pub items: Vec<Item>,
    /// What couldn't be read, and why.
    pub problems: Vec<String>,
}

impl Store {
    /// The directory `workline` keeps its items in.
    pub fn directory() -> PathBuf {
        let variable = |name| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
        let data = variable("WORKLINE_DIR").unwrap_or_else(|| {
            let shared = variable("XDG_DATA_HOME")
                .unwrap_or_else(|| env::home_dir().unwrap_or_default().join(".local").join("share"));
            shared.join("workline")
        });
        data.join("items")
    }
    /// Reads the items in `directory`. A file that can't be read is reported in `problems` and left out, and a missing
    /// directory is an empty store, as it is before the first item is added.
    pub fn load(directory: &Path) -> Store {
        let mut store = Store::default();
        for project in store.list(directory) {
            if !project.is_dir() {
                continue;
            }
            for file in store.list(&project) {
                if file.extension().is_none_or(|extension| extension != "md") {
                    continue;
                }
                let item = fs::read_to_string(&file).map_err(|error| error.to_string());
                match item.and_then(|text| Item::parse(&text)) {
                    Ok(item) => store.items.push(item),
                    Err(error) => store.problems.push(format!("{}: {error}", file.display())),
                }
            }
        }
        store.items.sort_by(|a, b| a.order().cmp(&b.order()));
        store
    }
    /// The paths in `directory`. Problems are noted.
    fn list(&mut self, directory: &Path) -> Vec<PathBuf> {
        let entries = fs::read_dir(directory).and_then(|entries| entries.map(|entry| Ok(entry?.path())).collect());
        match entries {
            Ok(paths) => paths,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                self.problems.push(format!("{}: {error}", directory.display()));
                Vec::new()
            }
        }
    }
    pub fn find(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }
    /// The projects that have items, by name, with how many are open.
    pub fn projects(&self) -> BTreeMap<&str, usize> {
        let mut projects = BTreeMap::new();
        for item in &self.items {
            *projects.entry(item.project.as_str()).or_default() += usize::from(item.is_open());
        }
        projects
    }
    /// The item's status, or for an open item with blockers, whether it is waiting for them or ready to resume.
    pub fn state<'a>(&self, item: &'a Item) -> &'a str {
        if !item.is_open() || item.blocked_by.is_empty() {
            &item.status
        } else if item.blocked_by.iter().filter_map(|id| self.find(id)).any(Item::is_open) {
            "waiting"
        } else {
            "unblocked"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, status: &str, more: &str) -> Item {
        Item::parse(&format!(
            "---\nid: {id}\nproject: p\nstatus: {status}\n{more}\n---\n\nBody\n"
        ))
        .unwrap()
    }

    #[test]
    fn parses() {
        let item = item("p-1", "open", "kind: todo\ntitle: Fix: the thing\nblocked_by: q-1, q-2");
        assert_eq!(item.title, "Fix: the thing");
        assert_eq!(item.blocked_by, ["q-1", "q-2"]);
        assert!(item.unblocks.is_empty());
        assert_eq!(item.body, "Body");
        assert!(Item::parse("no front matter").is_err());
        assert!(Item::parse("---\ntitle: No id\n---\n").is_err());
    }

    #[test]
    fn orders_by_number() {
        assert!(item("p-9", "open", "").order() < item("p-10", "open", "").order());
    }

    #[test]
    fn resolutions() {
        let mut closed = item("p-1", "done", "");
        assert_eq!(closed.resolution(), "");
        closed.body = "## Need\n\nX\n\n## Resolution (2026-01-01)\n\nUse Y.".to_string();
        assert_eq!(closed.resolution(), "Use Y.");
    }

    #[test]
    fn states() {
        let store = Store {
            items: vec![
                item("p-1", "open", ""),
                item("p-2", "done", ""),
                item("p-3", "open", "blocked_by: p-1, p-2"),
                item("p-4", "open", "blocked_by: p-2"),
                item("p-5", "done", "blocked_by: p-1"),
            ],
            problems: Vec::new(),
        };
        let states: Vec<&str> = store.items.iter().map(|item| store.state(item)).collect();
        assert_eq!(states, ["open", "done", "waiting", "unblocked", "done"]);
        assert_eq!(store.projects(), BTreeMap::from([("p", 3)]));
    }
}
