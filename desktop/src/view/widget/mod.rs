/**************************************************************************************************
 * @file app/view/widget/mod.rs
 * @authors Lucien
 * @brief
 * @n 按钮组件，提供应用程序的交互操作
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
**************************************************************************************************/


pub mod text;
pub mod button;
pub mod item;


/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use iced::{
    Element, 
    Length,
    widget::container,
    widget::Container,
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::app::{
    Message,
    style::theme::Theme,
};


pub fn pane<'a>(
        content: Element<'a, Message>,
        w: Length,
        h: Length,
    ) -> Container<'a, Message> {
    container(content).width(w).height(h).padding(2)
}




// type Renderer = iced::Renderer;
// pub type Button<'a, Message> = iced::widget::Button<'a, Message, Theme, Renderer>;
// // pub type Canvas<P, Message> = iced::widget::Canvas<P, Message, Theme, Renderer>;
// pub type Checkbox<'a, Message> = iced::widget::Checkbox<'a, Message, Theme, Renderer>;
// pub type Column<'a, Message> = iced::widget::Column<'a, Message, Theme, Renderer>;
// pub type ComboBox<'a, T, Message> = iced::widget::ComboBox<'a, T, Message, Theme, Renderer>;
// pub type Container<'a, Message> = iced::widget::Container<'a, Message, Theme, Renderer>;
// pub type DropDown<'a, Message> = iced_aw::widget::DropDown<'a, Message, Theme, Renderer>;
// pub type Element<'a, Message> = iced::Element<'a, Message, Theme, Renderer>;
// pub type Menu<'a, Message> = iced_aw::menu::Menu<'a, Message, Theme, Renderer>;
// pub type MenuBar<'a, Message> = iced_aw::menu::MenuBar<'a, Message, Theme, Renderer>;
// pub type MenuItem<'a, Message> = iced_aw::menu::Item<'a, Message, Theme, Renderer>;
// pub type PickList<'a, T, L, V, Message> =iced::widget::PickList<'a, T, L, V, Message, Theme, Renderer>;
// // pub type Quad<'a, Theme> = crate::widget::quad::Quad<'a, Theme>;
// pub type Radio<'a, Message> = iced::widget::Radio<'a, Message, Theme, Renderer>;
// pub type Row<'a, Message> = iced::widget::Row<'a, Message, Theme, Renderer>;
// pub type Scrollable<'a, Message> = iced::widget::Scrollable<'a, Message, Theme, Renderer>;
// pub type Slider<'a, T, Message> = iced::widget::Slider<'a, T, Message, Theme>;
// pub type Text<'a> = iced::widget::Text<'a, Theme, Renderer>;
// pub type TextInput<'a, Message> = iced::widget::TextInput<'a, Message, Theme, Renderer>;
// pub type Toggler<'a, Message> = iced::widget::Toggler<'a, Message, Theme, Renderer>;
// pub type Wrap<'a, Message, Direction> = iced_aw::widget::Wrap<'a, Message, Direction, Theme, Renderer>;