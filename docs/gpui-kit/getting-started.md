---
url: /docs/getting-started.md
description: Create, run, and understand your first GPUI Kit desktop application in three short steps.
---

# Getting Started

Build a desktop window with a label and a button in about 40 lines of Rust, then learn the three-part mental model behind every GPUI Kit app.

Complete [Installation](/docs/installation.md) first if you have not set up Rust and your platform build tools yet.

## 1. Create a project and add `gpui-kit`

```sh
cargo new gpui-hello
cd gpui-hello
cargo add gpui-kit@1.2.0
```

Or add `gpui-kit = "1.2.0"` under `[dependencies]` in `Cargo.toml` (see [Installation](/docs/installation.md#3-add-gpui-kit) for what the crate bundles).

## 2. Write your first view

Replace `src/main.rs` with:

```rust
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new("Hello, World!"))
            .child(
                Button::new("hello")
                    .primary()
                    .label("Click me")
                    .on_click(|_, _, _| println!("Clicked!")),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| HelloWorld)
            })
            .detach_and_log_err(cx);
        });
}
```

## 3. Run it

```sh
cargo run
```

The first build compiles all dependencies and takes a few minutes. When the window opens, you will see **Hello, World!** above a **Click me** button; clicking the button prints `Clicked!` in your terminal.

## How it works

1. **`application().with_assets(assets::Assets)`** creates the desktop app and registers the bundled icons.
2. **`init(cx)`** initializes GPUI Kit layers and component themes. Call it once before opening any window or creating components.
3. **`open_window(...)`** turns your closure's `Entity<HelloWorld>` into a window wrapped by [`Root`](/docs/window.md), which hosts dialogs, sheets, and notifications automatically. Return your content view, not another `Root`.
4. **`impl Render for HelloWorld`** returns an [element tree](/docs/element.md) each time the window redraws. Using `Label` instead of a bare string exposes the text to screen readers.

## The mental model

Every GPUI Kit view follows one short loop:

> **Diagram:** GPUI render loop: `Entity<View>` produces an Element tree built from RenderOnce components, with persistent state held in owned entities and updates triggered by events and cx.notify().
>
> Views hold persistent state in entities; `render()` returns disposable elements; events call `cx.notify()` to schedule the next frame.

- **Entities live across frames.** Your view (`Entity<View>`) and shared models (`Entity<Model>`) hold lasting state. See [Entity](/docs/entity.md).
- **Elements are rebuilt each redraw.** `render` returns a fresh element tree; call `cx.notify()` whenever state changes. See [Render](/docs/render.md).
- **Components are values rebuilt each render.** `Button`, `Input`, and friends implement [`RenderOnce`](/docs/render-once.md). Application-owned state, like the text in an `Input`, lives in an `Entity<InputState>` that your view owns and passes in.

## Complete stateful example

To see how retained `InputState`, `cx.subscribe_in`, `Checkbox`, `Switch`, `RadioGroup`, and `window.open_dialog` fit into one view, expand the compiled recipe below or read [`examples/ai_recipes/src/settings.rs`](https://github.com/longbridge/gpui-kit/blob/main/examples/ai_recipes/src/settings.rs) (`cargo test -p gpui-kit-recipes --test settings`).

**View the complete Settings recipe (119 lines)**


```rust
use gpui_kit::component::{
    ActiveTheme, IconName, WindowExt,
    button::Button,
    checkbox::Checkbox,
    form::{Field, Form},
    input::{Input, InputEvent, InputState},
    radio::RadioGroup,
    switch::Switch,
};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div,
};

pub struct Settings {
    name: Entity<InputState>,
    preview: SharedString,
    changes: usize,
    enabled: bool,
    remember: bool,
    delivery: Option<usize>,
    _subscriptions: Vec<Subscription>,
}

impl Settings {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
        let subscription = cx.subscribe_in(&name, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.preview = state.read(cx).value().to_string().into();
                this.changes += 1;
                cx.notify();
            }
        });
        Self {
            name,
            preview: "".into(),
            changes: 0,
            enabled: false,
            remember: false,
            delivery: Some(0),
            _subscriptions: vec![subscription],
        }
    }

    pub fn input(&self) -> Entity<InputState> {
        self.name.clone()
    }

    pub fn preview(&self) -> &SharedString {
        &self.preview
    }

    pub fn changes(&self) -> usize {
        self.changes
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child("Profile")
            .child(
                Form::new()
                    .child(Field::new().label("Name").child(Input::new(&self.name)))
                    .child(Field::new().label("Preview").child(self.preview.clone()))
                    .child(
                        Field::new().label_indent(false).child(
                            Checkbox::new("remember")
                                .label("Remember name")
                                .checked(self.remember)
                                .on_change(cx.listener(|this, value, _, cx| {
                                    this.remember = *value;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        Field::new().label_indent(false).child(
                            Switch::new("enabled")
                                .label("Enable notifications")
                                .checked(self.enabled)
                                .on_change(cx.listener(|this, value, _, cx| {
                                    this.enabled = *value;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        Field::new().label("Delivery").child(
                            RadioGroup::new("delivery")
                                .children(["Immediately", "Daily summary"])
                                .selected_index(self.delivery)
                                .on_change(cx.listener(|this, value, _, cx| {
                                    this.delivery = Some(*value);
                                    cx.notify();
                                })),
                        ),
                    )
                    .footer(
                        Button::new("about")
                            .label("About…")
                            .icon(IconName::Info)
                            .on_click(|_, window, cx| {
                                window.open_dialog(cx, |dialog, _, _| {
                                    dialog.title("About").child("A complete GPUI Kit window")
                                });
                            }),
                    ),
            )
    }
}
```


## Next steps

- **Own and update state:** continue to [Entity](/docs/entity.md), [Context](/docs/context.md), and [Render](/docs/render.md).
- **Pick ready-made controls:** explore the [GPUI Component catalog](/component.md) and [Icons & Assets](/docs/assets.md).
- **Structure a real app:** read the [Design Guides](/docs/design-guides.md) and [Organize large applications by capability](/docs/coding-guides.md#organize-large-applications-by-capability).
- **Test and ship:** check [Testing](/docs/test.md), [Accessibility](/docs/accessibility.md), and [Packaging](/docs/packaging.md).
- **Alternative backends & direct GPUI:** see [FAQ](/docs/faq.md#configuring-gpui-fast) for the optional `gpui-fast` backend, `gpui-pre`, and direct-GPUI macOS `font-kit` setup.

> Documentation license: original prose and illustrations for which GPUI Kit holds licensing rights are also offered under CC BY 4.0. When copying or adapting, credit GPUI Kit, link the source (https://gpui-kit.com/docs/getting-started) and https://creativecommons.org/licenses/by/4.0/, and indicate changes. Code examples and software source use Apache-2.0; third-party material retains its terms; existing Apache-2.0 permissions remain.
