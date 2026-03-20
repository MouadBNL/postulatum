use std::path::PathBuf;

use iced::{Element, advanced::Widget, widget::text};

use crate::utils::action;

#[derive(Debug, Default)]
pub struct OpenFile {
    file: Option<PathBuf>,
}

#[derive(Clone)]
enum Message {
    Click,
}
impl OpenFile {
    pub fn new() -> Self {
        OpenFile { file: None }
    }
    pub fn view(&self) -> Element<'_, Message> {
        action(text("Open File"), "Open file", Some(Message::Click)).into()
    }
}



impl <'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for OpenFile {
    fn size(&self) -> iced::Size<iced::Length> {
        todo!()
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        todo!()
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        todo!()
    }
}

impl<'a, Message> From<OpenFile> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(value: OpenFile) -> Self {
        Self::new(value)
    }
}

pub fn open_file() -> OpenFile {
    OpenFile::new()
}
