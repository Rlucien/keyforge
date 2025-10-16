/**************************************************************************************************
 * @file app/view/widget/menuitem.rs
 * @authors Lucien
 * @brief
 * @n 菜单栏的 item 组件，提供应用程序的顶部导航和功能操作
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
    Element, Length,
    widget::{
        center, Button, Row,
        horizontal_space, row,
        container, Container
    },
    alignment::{
        Horizontal, Vertical
    },
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::{
    types::{
        icon::FontIcon,
        lang::UIText,
    },
};
use crate::view::widget::text;



/**************************************************************************************************
 * Function: menu_base
 * Parameter:
 *    - content: 菜单内容
 * Return:
 *    - Button: 菜单按钮
 * Description: 创建菜单按钮
**************************************************************************************************/
fn item_base<'a, Message>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message>
where
    Message: 'a + Clone,
{
    Button::new(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([2, 2])
        // .style(ButtonType::Standard)
}


/**************************************************************************************************
 * Function: menu_icon
 * Parameter:
 *    - icon: 菜单图标
 * Return:
 *    - Button: 菜单按钮
 * Description: 创建菜单图标按钮
**************************************************************************************************/
pub fn item_icon<'a, Message>(icon: FontIcon) -> Button<'a, Message>
where
    Message: 'a + Clone,
{
    item_base(
        center(
            Row::new()
                .push(
                    text::icon(icon.codepoint())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(Horizontal::Center)
                        .align_y(Vertical::Center)
                )
                .height(Length::Fill)
                .width(Length::Fill)
                .align_y(Vertical::Center)
        )
        .width(Length::Fill)
        .height(Length::Fill)
    )
}



/**************************************************************************************************
 * Function: menu_label
 * Parameter:
 *    - label: 菜单标签
 * Return:
 *    - Button: 菜单按钮
 * Description: 创建菜单标签按钮
**************************************************************************************************/
pub fn item_label<'a, Message>(label: &'a str) -> Button<'a, Message>
where
    Message: 'a + Clone,
{
    item_base(
        text::regular(label)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
}

/**************************************************************************************************
 * Function: item_content
 * Parameter:
 *    - icon: 菜单图标
 *    - label: 菜单标签
 * Return:
 *    - Button: 菜单按钮
 * Description: 创建菜单图标按钮
**************************************************************************************************/
pub fn item_content<'a, Message>(icon: FontIcon, label: &'a str) -> Button<'a, Message>
where
    Message: 'a + Clone,
{
    item_base(
        Row::new()
            .push(
                text::icon(icon.codepoint())
                    // .size(FONT_SIZE_STANDARD)
                    .size(24.0)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
            )
            .push(
                text::regular(label)
                    .height(Length::Fill)
                    .align_y(Vertical::Center)
            )
            .push(horizontal_space())
            .height(Length::Fill)
            .width(Length::Fill)
            .spacing(8)
            .align_y(Vertical::Center)
    )
}


/**************************************************************************************************
 * Function: menu_drop
 * Parameter:
 *    - content: 菜单内容
 * Return:
 *    - Button: 菜单按钮
 * Description: 创建下拉菜单按钮
**************************************************************************************************/
pub fn item_drop<'a, Message>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message>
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
    .height(Length::Fill)
}


// pub fn menu_top<'a, Message>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message>
// where
//     Message: 'a + Clone,
// {
//     Button::new(content)
//         .width(Length::Fill)
//         .height(Length::Fill)
//         .padding([0, 0])
//         // .style(style::button::flyout)
// }


/**************************************************************************************************
 * Declaration MenuGroup Struct
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub struct ItemGroup<M> {
    pub title: UIText,
    pub icon: Option<FontIcon>,
    pub expand: bool,
    pub width: f32,
    pub items: Vec<Item<M>>,
}


/**************************************************************************************************
 * Declaration MenuItem Struct
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub struct Item<M> {
    pub label: UIText,
    pub icon: Option<FontIcon>,
    pub enabled: bool,
    pub on_click: Option<M>,        // 节点的点击事件
    pub sub_items: Option<Vec<Item<M>>>,     // 空表示叶子
}

pub fn pane<M>(
        content: Element<M>,
        w: Length,
        h: Length,
    ) -> Container<M> {
    container(content).width(w).height(h).padding(2)
}