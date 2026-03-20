use iced::{
    Element,
    widget::{button, center_x, container, tooltip},
};

pub fn action<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    label: &'a str,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let action = button(center_x(content)).width(96);

    if let Some(on_press) = on_press {
        tooltip(action.on_press(on_press), label, tooltip::Position::FollowCursor)
            .style(container::rounded_box)
            .into()
    } else {
        action.style(button::secondary).into()
    }
}

