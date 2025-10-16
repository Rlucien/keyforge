


use iced::advanced::text;
use iced::alignment::{Alignment, Horizontal};
use iced::Length;

use iced::widget::{Column, Container, Text};
use iced::Element;

pub fn empty () -> Element {


    let message = if let Some(message) = message {
        Text::new("Loading...")
            .size(FONT_SIZE_STANDARD)
            .width(Length::Fill)
            .align_x(Horizontal::Center)
    };

    let content = Column::new()
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .spacing(SPACING_NORMAL)

        .push(message);

    Container::new(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .center(Length::Fill)
        .into()
}