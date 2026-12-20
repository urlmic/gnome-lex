use gesetze::{
    db::Database,
    reader_slice::{self, Page},
};
use gpui::*;
use gpui_component::{
    button::*,
    input::{Input, InputState},
    Disableable, Root,
};
use std::path::PathBuf;

struct Reader {
    path: PathBuf,
    page: Page,
    inputs: Vec<Entity<InputState>>,
    history: Vec<i64>,
    status: String,
    busy: bool,
}
impl Reader {
    fn inputs(page: &Page, window: &mut Window, cx: &mut Context<Self>) -> Vec<Entity<InputState>> {
        page.blocks
            .iter()
            .map(|text| {
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .multi_line(true)
                        .rows((text.chars().count() / 70 + 2).max(3))
                        .default_value(text.clone())
                })
            })
            .collect()
    }
    fn new(path: PathBuf, page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            path,
            inputs: Self::inputs(&page, window, cx),
            page,
            history: vec![],
            status: String::new(),
            busy: false,
        }
    }
    fn request(
        &mut self,
        query: impl FnOnce(&Database) -> Result<Page, String> + Send + 'static,
        mode: Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.status.clear();
        cx.notify();
        let path = self.path.clone();
        let task = cx.background_spawn(async move {
            let db = Database::open(&path).map_err(|e| e.to_string())?;
            query(&db)
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.busy = false;
                match result {
                    Ok(page) => {
                        match mode {
                            Mode::Navigate if page.id != this.page.id => {
                                this.history.push(this.page.id)
                            }
                            Mode::Back => {
                                this.history.pop();
                            }
                            Mode::Mark => this.status = "Markierung gespeichert".into(),
                            _ => {}
                        }
                        this.inputs = Self::inputs(&page, window, cx);
                        this.page = page;
                    }
                    Err(e) => this.status = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn mark(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.inputs[index].clone();
        let selected = input.update(cx, |state, cx| {
            EntityInputHandler::selected_text_range(state, true, window, cx)
        });
        let Some(selection) = selected else {
            return;
        };
        let displayed = input.read(cx).value().to_string();
        let id = self.page.id;
        self.request(
            move |db| {
                reader_slice::highlight(
                    db,
                    id,
                    index + 1,
                    selection.range.start,
                    selection.range.end,
                    &displayed,
                )
            },
            Mode::Mark,
            window,
            cx,
        );
    }
}
enum Mode {
    Navigate,
    Back,
    Mark,
}
impl Render for Reader {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut blocks = div().flex().flex_col().gap_3();
        for (index, input) in self.inputs.iter().enumerate() {
            blocks =
                blocks.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(Input::new(input).disabled(true))
                        .child(
                            Button::new(("mark", index))
                                .label("Auswahl markieren")
                                .disabled(self.busy)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.mark(index, window, cx)
                                })),
                        ),
                );
        }
        let mut links = div().flex().flex_wrap().gap_2();
        for (index, link) in self.page.links.iter().enumerate() {
            let target = link.target_id;
            links = links.child(
                Button::new(("ref", index))
                    .label(link.label.clone())
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.request(
                            move |db| reader_slice::page(db, target),
                            Mode::Navigate,
                            window,
                            cx,
                        )
                    })),
            );
        }
        if self.page.links.is_empty() {
            links = links.child("Keine auflösbaren Normverweise");
        }
        let mut annotations = div().flex().flex_col().gap_1();
        for a in &self.page.annotations {
            annotations = annotations.child(if a.orphaned {
                format!("{} (verwaist)", a.quote)
            } else {
                a.quote.clone()
            });
        }
        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .id("reader")
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("start")
                            .label("§ 433")
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request(
                                    |db| reader_slice::bgb_norm(db, "§ 433"),
                                    Mode::Navigate,
                                    window,
                                    cx,
                                )
                            })),
                    )
                    .child(
                        Button::new("references")
                            .label("§ 437")
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.request(
                                    |db| reader_slice::bgb_norm(db, "§ 437"),
                                    Mode::Navigate,
                                    window,
                                    cx,
                                )
                            })),
                    )
                    .child(
                        Button::new("back")
                            .label("Zurück")
                            .disabled(self.busy || self.history.is_empty())
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(id) = this.history.last().copied() {
                                    this.request(
                                        move |db| reader_slice::page(db, id),
                                        Mode::Back,
                                        window,
                                        cx,
                                    );
                                }
                            })),
                    ),
            )
            .child(div().text_xl().child(self.page.title.clone()))
            .child(self.status.clone())
            .child(blocks)
            .child("Verweise")
            .child(links)
            .child("Markierungen")
            .child(annotations)
    }
}
fn main() {
    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("usage: lex-gpui-spike PATH_TO_EXISTING_DB"),
    );
    assert!(path.is_file(), "Choose an existing database");
    let page = reader_slice::bgb_norm(&Database::open(&path).expect("open database"), "§ 433")
        .expect("load BGB");
    Application::new().run(move |cx| {
        gpui_component::init(cx);
        cx.open_window(WindowOptions::default(), move |window, cx| {
            let reader = cx.new(|cx| Reader::new(path, page, window, cx));
            cx.new(|cx| Root::new(reader, window, cx))
        })
        .expect("open window");
        cx.activate(true);
    });
}
