/**************************************************************************************************
 * @file app/style/component/button.rs
 * @authors Lucien
 * @brief
 * @n 按钮组件，提供应用程序的按键主题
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
    alignment::{Horizontal, Vertical},
    widget::{center, row, Row, Button},
    Length, Element, 
    
};
use iced_aw::DropDown;

/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::{
        widget::button,
        types::{
            icon::FontIcon,
        }
    };
use crate::view::widget::{

        text,
};

/**************************************************************************************************
 * Function: primary
 * Parameter:
 *    - theme: &Theme - 主题
 *    - status: Status - 状态
 * Return:
 *    - Style: 按钮样式
 * Description: 按钮组件结构体
**************************************************************************************************/
pub fn standard<'a, Message>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    Button::new(content)
        .height(32)
        // .style(secondary)
}


/**************************************************************************************************
 * Function: primary
 * Parameter:
 *    - theme: &Theme - 主题
 *    - status: Status - 状态
 * Return:
 *    - Style: 按钮样式
 * Description: 按钮组件结构体
**************************************************************************************************/
pub fn dropdown<'a, Message>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message>
where
    Message: 'a + Clone,
{
    Button::new(
        Row::new()
            .push(content.into())
            .push(text::icon(FontIcon::ChevronDown.codepoint()).size(8))
            .height(Length::Fill)
            .spacing(8)
            .align_y(Vertical::Center),
    )
    .height(32.0)
}

pub fn split<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    overlay: impl Into<Element<'a, Message>>,
    on_open: Message,
    on_dismiss: Message,
    expanded: bool,
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    let indicator = Button::new(
        text::icon(FontIcon::ChevronDown.codepoint())
            .size(10)
            .align_y(Vertical::Center),
    )
    .height(32)
    .on_press(on_open);
    // .style(style::button::split_indicator);
    let underlay = Row::new().push(content).push(indicator);

    DropDown::new(underlay, overlay, expanded)
        .width(Length::Shrink)
        .on_dismiss(on_dismiss)
        .into()
}
