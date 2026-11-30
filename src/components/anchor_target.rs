use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, StatefulInteractiveElement, Styled, Window, canvas, div, rgb,
};

type AnchorClickHandler = Rc<dyn Fn(&Bounds<Pixels>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct AnchorTarget {
    id: ElementId,
    child: Option<AnyElement>,
    click_handler: Option<AnchorClickHandler>,
}

impl AnchorTarget {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            child: None,
            click_handler: None,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click_handler = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AnchorTarget {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let target = match self.child {
            Some(child) => div().child(child),
            None => div(),
        };

        let bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
        let measured_bounds = Rc::clone(&bounds);

        div()
            .id(self.id)
            .relative()
            .child(
                canvas(
                    move |rect, _, _| measured_bounds.set(Some(rect)),
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(target)
            .on_click(move |_, window, app| {
                if let (Some(rect), Some(handler)) = (bounds.get(), self.click_handler.as_ref()) {
                    handler(&rect, window, app)
                }
            })
    }
}
