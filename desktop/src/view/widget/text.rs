/**************************************************************************************************
 * @file app/view/widget/text.rs
 * @authors Lucien
 * @brief
 * @n 文本组件，提供应用程序的文本显示和操作
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
**************************************************************************************************/


/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use iced::{
    Pixels,
    widget::{text, Text},
    widget::text::LineHeight,
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::app::{
    style::types::{
        font::{
            LXGWWENKAI,
            LXGWWENKAI_BOLD,
            LXGWWENKAI_LIGHT,
            FONT_ICON,
        },
    }
};


// font family: LXGWWenKai bold
pub fn bold<'a>(fragment: impl text::IntoFragment<'a>) -> Text<'a> {
    Text::new(fragment)
        .font(LXGWWENKAI_BOLD)
        .size(14)
        .line_height(LineHeight::Absolute(Pixels(20.0)))
}

#[allow(dead_code)]
// font family: LXGWWenKai light
pub fn light<'a>(fragment: impl text::IntoFragment<'a>) -> Text<'a> {
    Text::new(fragment)
        .font(LXGWWENKAI_LIGHT)
        .size(14)
        .line_height(LineHeight::Absolute(Pixels(20.0)))
}

pub fn regular<'a>(fragment: impl text::IntoFragment<'a>) -> Text<'a> {
    Text::new(fragment)
        .font(LXGWWENKAI)
        .size(14)
        .line_height(LineHeight::Absolute(Pixels(20.0)))
}

pub fn icon<'a>(codepoint: char) -> Text<'a> {
    text(codepoint)
        .font(FONT_ICON)
        .shaping(iced::widget::text::Shaping::Advanced)
}


