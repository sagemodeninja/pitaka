use gpui::{
    App, AppContext, Bounds, Pixels, Point, Render, Size, Window, WindowBounds, WindowKind,
    WindowOptions, point, px, size,
};
use gpui_kit::open_window;

pub enum PopupWindowPlacement {
    Left,
    Top,
    Right,
    Bottom,
}

pub struct PopupWindowOptions {
    pub width: Pixels,
    pub height: Pixels,
    pub placement: PopupWindowPlacement,
}

pub fn open_popup_window(
    options: PopupWindowOptions,
    cx: &mut App,
    window: &mut Window,
    anchor: &Bounds<Pixels>,
    view: impl Render,
) {
    let size = size(options.width, options.height);

    let origin = get_origin(&size, window.bounds(), anchor, options.placement);
    let display_id = window.display(cx).map(|display| display.id());

    let options = WindowOptions {
        focus: true,
        titlebar: None,
        is_movable: false,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, size))),
        display_id,
        kind: WindowKind::Floating,
        ..Default::default()
    };

    if let Err(error) = open_window(options, cx, |window, cx| {
        cx.new(|cx| {
            cx.observe_window_activation(window, |_, window, _| {
                if !window.is_window_active() {
                    window.remove_window();
                }
            })
            .detach();

            view
        })
    }) {
        eprintln!("Could not open popup: {error}")
    }
}

fn get_origin(
    size: &Size<Pixels>,
    window_bounds: Bounds<Pixels>,
    anchor_bounds: &Bounds<Pixels>,
    placement: PopupWindowPlacement,
) -> Point<Pixels> {
    let mut origin = window_bounds.origin;

    let anchor_left = anchor_bounds.left();
    let anchor_top = anchor_bounds.top();
    let anchor_right = anchor_bounds.right();
    let anchor_bottom = anchor_bounds.bottom();

    match placement {
        PopupWindowPlacement::Left => {
            origin.x += anchor_left - size.width;
        }
        PopupWindowPlacement::Right => {
            origin.x += anchor_right;
        }
        _ => {
            let anchor_width = anchor_right - anchor_left;
            origin.x += anchor_left - (size.width / 2.0) + (anchor_width / 2.0);
        }
    };

    match placement {
        PopupWindowPlacement::Top => {
            origin.y += anchor_top - size.height;
        }
        PopupWindowPlacement::Bottom => {
            origin.y += anchor_bottom;
        }
        _ => {
            let anchor_height = anchor_bottom - anchor_top;
            origin.y += anchor_top - (size.height / 2.0) + (anchor_height / 2.0);
        }
    };

    origin
}
