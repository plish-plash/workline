//! workline-viewer: a window that shows workline's items: the projects, the items of the one selected, and the details
//! of the item selected. It only reads the store, when it starts and on Refresh; changes are made with `workline`.

mod store;

use std::{cell::Cell, rc::Rc};

use silica_app::WindowOptions;
use silica_gui::*;
#[cfg(target_os = "linux")]
use silica_wayland::run;
#[cfg(not(target_os = "linux"))]
use silica_winit::run;

use crate::store::{Item, Store};

/// Which items the table shows, by status.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Open,
    Closed,
    All,
}

/// The app's state: what was read, and what to show of it.
#[derive(Clone)]
struct Viewer {
    store: Rc<Store>,
    /// The project whose items are shown, or `None` for every project's.
    project: Option<String>,
    show: Show,
    /// The window's parts, for event handlers. `None` until it is built.
    view: Rc<Cell<Option<ItemsView>>>,
}

impl Viewer {
    fn load() -> Viewer {
        Viewer {
            store: Rc::new(Store::load(&Store::directory())),
            project: None,
            show: Show::Open,
            view: Rc::default(),
        }
    }
    /// The rows of the items to show.
    fn rows(&self) -> Vec<Row> {
        let items = self.store.items.iter().filter(|item| {
            let shown = match self.show {
                Show::Open => item.is_open(),
                Show::Closed => !item.is_open(),
                Show::All => true,
            };
            shown && self.project.as_ref().is_none_or(|project| *project == item.project)
        });
        items
            .map(|item| Row {
                state: self.store.state(item).to_string(),
                item: item.clone(),
            })
            .collect()
    }
    /// The sidebar's entries: every project, and each one.
    fn projects(&self) -> Vec<Project> {
        let projects = self.store.projects();
        let all = Project {
            name: None,
            open: projects.values().sum(),
        };
        let each = projects.into_iter().map(|(name, open)| Project {
            name: Some(name.to_string()),
            open,
        });
        std::iter::once(all).chain(each).collect()
    }
    /// What the user should know about the store: that it is empty, or what couldn't be read. Usually nothing.
    fn notice(&self) -> String {
        let problems = &self.store.problems;
        if self.store.items.is_empty() && problems.is_empty() {
            return format!("There are no items in {}.", Store::directory().display());
        }
        let lines: Vec<String> = problems
            .iter()
            .map(|problem| format!("Couldn't read {problem}"))
            .collect();
        lines.join("\n")
    }
    /// Shows the items again, after what to show changed.
    fn update(&self, gui: &mut Gui) {
        if let Some(view) = self.view.get() {
            view.update(gui, self);
        }
    }
}

/// An entry of the sidebar.
#[derive(Clone)]
struct Project {
    /// `None` for every project.
    name: Option<String>,
    open: usize,
}

/// A row of the table.
#[derive(Clone)]
struct Row {
    item: Item,
    /// See [`Store::state`].
    state: String,
}

/// The parts of the window that show the items.
#[derive(Clone, Copy)]
struct ItemsView {
    table: WidgetId<ListView<Row>>,
    /// Below the table, shown only while there is something to say.
    notice: WidgetId<Label>,
    details: Details,
    /// Between the details and the rest of the window. It shows the details only while an item is selected.
    splitter: WidgetId<Splitter>,
}

impl ItemsView {
    fn selected(self, gui: &Gui) -> Option<String> {
        let row = self.table.item(gui, self.table.selected_index(gui)?)?;
        Some(row.item.id)
    }
    /// Shows the viewer's items, keeping the selection if the selected item is still among them.
    fn update(self, gui: &mut Gui, viewer: &Viewer) {
        let selected = self.selected(gui);
        let notice = viewer.notice();
        let visibility = if notice.is_empty() {
            Visibility::Collapsed
        } else {
            Visibility::Visible
        };
        self.notice.set_text(gui, &notice);
        gui.set_visibility(self.notice, visibility);
        self.table.set_items(gui, viewer.rows());
        // The table sorts its items, so the item's place is only known now.
        let index = selected.and_then(|id| {
            (0..self.table.len(gui)).find(|index| self.table.item(gui, *index).is_some_and(|row| row.item.id == id))
        });
        self.table.set_selected_index(gui, index);
        self.show_selected(gui, viewer);
    }
    /// Shows the selected item's details, or hides their pane if nothing is selected.
    fn show_selected(self, gui: &mut Gui, viewer: &Viewer) {
        let selected = self.selected(gui);
        let item = selected.and_then(|id| viewer.store.find(&id));
        if let Some(item) = item {
            self.details.show(gui, &viewer.store, item);
        }
        self.splitter.set_pane_shown(gui, item.is_some());
        // The pane may have opened over the item.
        if let Some(index) = self.table.selected_index(gui) {
            self.table.reveal_item(gui, index);
        }
    }
}

/// The pane with the selected item's details.
#[derive(Clone, Copy)]
struct Details {
    area: WidgetId<ScrollArea>,
    title: WidgetId<Label>,
    /// What is below the title, built again for each item.
    content: NodeId,
}

impl Details {
    /// Builds the pane, with a button that runs `close` beside the title.
    fn build(gui: &mut Gui, close: CommandId) -> Details {
        // TODO(workline-1): as in `add`.
        let title = Label::builder("").font(FontRole::TITLE).grow().build(gui);
        let close = Button::command_builder(close).build(gui);
        let header = Gui::row()
            .gap(MetricRole::SPACING_RELATED)
            .cross_align(Align::Start)
            .child(title)
            .child(close)
            .build(gui);
        let content = Gui::column().gap(MetricRole::SPACING_UNRELATED).build(gui);
        let area = ScrollArea::builder()
            .child(
                Gui::column()
                    .gap(MetricRole::SPACING_UNRELATED)
                    .child(header)
                    .child(content)
                    .build(gui),
            )
            .vertical_scroll()
            .build(gui);
        Details { area, title, content }
    }
    /// Adds a label below the others.
    ///
    /// TODO(workline-1): a word wider than the pane widens the label, and the ends of its lines are clipped.
    fn add(self, gui: &mut Gui, label: LabelBuilder) {
        label.parent(self.content).build(gui);
    }
    /// Shows `item` as `workline show` does, with what its blockers delivered.
    fn show(self, gui: &mut Gui, store: &Store, item: &Item) {
        gui.delete_children(self.content);
        self.title.set_text(gui, &item.title);
        let mut facts = vec![format!("{} · {} · {}", item.id, item.kind, store.state(item))];
        let mut dates = format!("Created {}", item.created);
        if !item.closed.is_empty() {
            dates += &format!(", closed {}", item.closed);
        }
        facts.push(dates);
        if !item.from.is_empty() {
            facts.push(format!("Requested by {}", item.from));
        }
        if !item.unblocks.is_empty() {
            facts.push(format!("Unblocks {}", item.unblocks.join(", ")));
        }
        if !item.blocked_by.is_empty() {
            facts.push(format!("Blocked by {}", item.blocked_by.join(", ")));
        }
        self.add(gui, Label::builder(&facts.join("\n")).color(ColorRole::FOREGROUND_DIM));
        if !item.body.is_empty() {
            self.add(gui, Label::builder(&item.body));
        }
        for id in &item.blocked_by {
            let (heading, resolution) = match store.find(id) {
                Some(blocker) => (
                    format!("Blocker {id} ({}): {}", blocker.status, blocker.title),
                    if blocker.is_open() { "" } else { blocker.resolution() },
                ),
                None => (format!("Blocker {id} (missing)"), ""),
            };
            self.add(gui, Label::builder(&heading).font(FontRole::HEADING));
            if !resolution.is_empty() {
                self.add(gui, Label::builder(resolution));
            }
        }
    }
}

/// An item's ID. In a narrow column, the project's name is shortened rather than the number after it.
fn id_cell(gui: &mut Gui, row: &Row) -> NodeId {
    let id = &row.item.id;
    let (project, number) = id.split_at(id.rfind('-').unwrap_or(id.len()));
    let project = Label::builder(project).ellipsize().shrink(Shrink::Squeeze).build(gui);
    let number = Label::builder(number).build(gui);
    Gui::row().child(project).child(number).build(gui)
}

fn build_gui(gui: &mut Gui, viewer: &Viewer) -> NodeId {
    let notice = Label::builder("").color(ColorRole::FOREGROUND_DIM).build(gui);
    // In a narrow table, the title keeps its width, and the last columns are left out.
    let columns = [
        Column::new("ID", id_cell)
            .width(31)
            .sort_by(|a, b| a.item.order().cmp(&b.item.order())),
        Column::text("Title", |row: &Row| row.item.title.clone())
            .width(64)
            .grow()
            .sort_by(|a, b| a.item.title.to_lowercase().cmp(&b.item.title.to_lowercase())),
        Column::text("Kind", |row: &Row| row.item.kind.clone())
            .width(17)
            .sort_by(|a, b| a.item.kind.cmp(&b.item.kind)),
        Column::text("Status", |row: &Row| row.state.clone())
            .width(27)
            .sort_by(|a, b| a.state.cmp(&b.state)),
    ];
    let table = ListView::table_builder("Items", columns)
        .sort(Sort::ascending(0))
        .grow()
        .build(gui, |mut context, _| {
            let (gui, viewer) = context.gui_and_app::<Viewer>();
            if let Some(view) = viewer.view.get() {
                view.show_selected(gui, viewer);
                view.details.area.set_scroll(gui, Axis::Vertical, 0.0);
            }
        });

    let show = [(Show::Open, "Open"), (Show::Closed, "Closed"), (Show::All, "All")];
    let show = SegmentedControl::builder("Show", show)
        .value(viewer.show)
        .build(gui, |mut context, show| {
            let (gui, viewer) = context.gui_and_app::<Viewer>();
            viewer.show = show;
            viewer.update(gui);
        });

    let projects = ListView::builder("Projects", |gui, project: &Project| {
        let name = project.name.as_deref().unwrap_or("All projects");
        let name = Label::builder(name).ellipsize().grow().build(gui);
        let open = Label::builder(&project.open.to_string()).build(gui);
        Gui::row()
            .gap(MetricRole::SPACING_RELATED)
            .grow()
            .child(name)
            .child(open)
            .build(gui)
    })
    .items(viewer.projects())
    .selected_index(0)
    .build(gui, |mut context, index| {
        let list = context.widget();
        let (gui, viewer) = context.gui_and_app::<Viewer>();
        viewer.project = list.item(gui, index).and_then(|project| project.name);
        viewer.update(gui);
    });

    let refresh = Command::builder("Refresh")
        .icon(IconRole::VIEW_REFRESH)
        .shortcut(Shortcut::new(Modifiers::NONE, Key::F5))
        .build(gui, move |mut context| {
            let (gui, viewer) = context.gui_and_app::<Viewer>();
            viewer.store = Rc::new(Store::load(&Store::directory()));
            let entries = viewer.projects();
            // A project whose items are all gone isn't listed any more.
            let index = entries.iter().position(|project| project.name == viewer.project);
            if index.is_none() {
                viewer.project = None;
            }
            projects.set_items(gui, entries);
            projects.set_selected_index(gui, Some(index.unwrap_or(0)));
            viewer.update(gui);
        });
    gui.set_app_actions([refresh]);

    // The list always has an item selected once the user selected one, so hiding the details takes a command.
    let close = Command::builder("Close Details")
        .icon_only(IconRole::WINDOW_CLOSE)
        .shortcut(Shortcut::new(Modifiers::NONE, Key::Escape))
        .build(gui, move |mut context| {
            let (gui, viewer) = context.gui_and_app::<Viewer>();
            table.set_selected_index(gui, None);
            viewer.update(gui);
        });
    let details = Details::build(gui, close);

    let filter = Gui::row().child(show).build(gui);
    let items = Gui::column()
        .gap(MetricRole::SPACING_UNRELATED)
        .min_width(60)
        .child(filter)
        .child(table)
        .child(notice)
        .build(gui);
    let lists = Splitter::builder("Projects", projects, items)
        .pane_width(170)
        .min_width(105)
        .min_height(60)
        .build(gui);
    // The details are at the right of a wide window, and along the whole bottom of a tall one.
    let splitter = Splitter::builder("Details", lists, details.area)
        .direction(SplitDirection::Automatic)
        .sized_pane(SplitPane::Second)
        .pane_width(400)
        .pane_height(300)
        .pane_shown(false)
        .build(gui);
    viewer.view.set(Some(ItemsView {
        table,
        notice,
        details,
        splitter,
    }));
    viewer.update(gui);
    splitter.into()
}

fn main() {
    let options = WindowOptions::new("Workline")
        .app_id("workline-viewer")
        .size(LogicalSize::new(1200, 720));
    let themes = Themes::built_in_with(Some(&SystemFonts::new()));
    let viewer = Viewer::load();
    let state = viewer.clone();
    run(options, themes, state, move |gui| build_gui(gui, &viewer));
}
