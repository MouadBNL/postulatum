use iced::{
    Alignment, Element, Length::Fill, Size, widget::{
        column, container, row,
        space::horizontal,
        text, text_editor,
    }
};

use crate::{utils::action, widgets::open_file::open_file};
mod utils;
mod widgets;

#[derive(Debug)]
struct Editor {
    content: text_editor::Content,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    NewFile,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            content: text_editor::Content::with_text(include_str!("main.rs")),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
            }
            Message::NewFile => {
                println!("New file");
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let controls = row![
            action(text("New File"), "New File", Some(Message::NewFile)),
            action(text("Open"), "Open", Some(Message::NewFile)),
            open_file(),
            horizontal()
        ]
        .spacing(10)
        .align_y(Alignment::Start);
        let input = text_editor(&self.content)
            .height(Fill)
            .on_action(Message::Edit);

        let position = {
            let cursor = self.content.cursor();
            text(format!(
                "{}:{}",
                cursor.position.line + 1,
                cursor.position.column + 1
            ))
        };

        let status_bar = row![text("main.rs"), horizontal(), position,];

        container(column![controls, input, status_bar].spacing(12))
            .padding(10)
            .into()
    }
}
impl Default for Editor {
    fn default() -> Self {
        Editor::new()
    }
}

fn main() -> iced::Result {
    iced::application(Editor::new, Editor::update, Editor::view)
        .position(iced::window::Position::Centered)
        .window_size(Size {
            width: 1280.0,
            height: 720.0,
        })
        .run()
}
