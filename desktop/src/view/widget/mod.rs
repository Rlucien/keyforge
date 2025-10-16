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
    // Element, 
    Length,
    widget::container,
    // widget::Container,
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::{
    theme::Theme,
};
use crate::app::Message;







pub type Button<'a, Message> = iced::widget::Button<'a, Message, Theme>;
pub type Card<'a, Message> = iced_aw::Card<'a, Message, Theme>;
pub type Checkbox<'a, Message> = iced::widget::Checkbox<'a, Message, Theme>;
pub type Column<'a, Message> = iced::widget::Column<'a, Message, Theme>;
pub type Container<'a, Message> = iced::widget::Container<'a, Message, Theme>;
pub type Element<'a, Message> = iced::Element<'a, Message, Theme>;

pub mod menu {
    use crate::style::theme::Theme;
    use iced::Renderer;

    pub type Menu<'a, Message> = iced_aw::menu::Menu<'a, Message, Theme, Renderer>;
    pub type MenuBar<'a, Message> = iced_aw::menu::MenuBar<'a, Message, Theme, Renderer>;
    pub type Item<'a, Message> = iced_aw::menu::Item<'a, Message, Theme, Renderer>;
}

pub type Row<'a, Message> = iced::widget::Row<'a, Message, Theme>;
pub type Rule<'a> = iced::widget::Rule<'a, Theme>;
pub type Scrollable<'a, Message> = iced::widget::Scrollable<'a, Message, Theme>;
pub type Tabs<'a, Message, TabId> = iced_aw::Tabs<'a, Message, TabId, Theme>;
pub type Text<'a> = iced::widget::Text<'a, Theme>;
pub type TextInput<'a, Message> = iced::widget::TextInput<'a, Message, Theme>;
