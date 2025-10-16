
/**************************************************************************************************
 * @file checkbox.rs
 * @authors Lucien
 * @brief
 * @n the app module provides the main application structure and logic.
 * @n It manages the application state, including the current page, sidebar mode,
 * @n body and footer pages, and window size.
 * @n It also handles user interactions and updates the view accordingly.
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
    border::Radius,
    widget::{
        checkbox::{
            Catalog, Status, Style
        },
    },
    Border, Background, Shadow, Vector,
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::{
    theme::Theme,
};

/**************************************************************************************************
 * 实现 Theme 样式管理的接口
**************************************************************************************************/
impl Catalog for Theme {
    type Class<'a> = CheckboxType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        match status {
            Status::Active { is_checked } => class.active(self, is_checked),
            Status::Disabled { is_checked } => class.disabled(self, is_checked),
            Status::Hovered { is_checked } => class.hovered(self, is_checked),
        }
    }
}


/**************************************************************************************************
 * Enum CheckboxType
**************************************************************************************************/ 
#[derive(Default)]
pub enum CheckboxType {
    #[default]
    Standard,
    Round,
    Alert,
}


/**************************************************************************************************
 * Enum CheckboxType Implement
**************************************************************************************************/
impl CheckboxType {
    fn active(&self, theme: &Theme, is_checked: bool) -> Style {
        let colors = theme.palette();
        Style {
            background: match self {
                CheckboxType::Standard => Background::Color(colors.button_base_fill_active),
                CheckboxType::Round => Background::Color(colors.button_base_fill_active),
                CheckboxType::Alert => Background::Color(colors.button_alert_fill_active),
            },
            icon_color: match self {
                CheckboxType::Standard => colors.icon_base_fill_active,
                CheckboxType::Round => colors.icon_base_fill_active,
                CheckboxType::Alert => colors.icon_alert_fill_active,
            },
            border: Border {
                radius: Radius::new(4.0),
                width: if is_checked { 2.0 } else { 0.0 },
                color: colors.button_base_border_active,
            },
            text_color: Some(match self {
                CheckboxType::Standard => colors.text_base_fill_active,
                CheckboxType::Round => colors.text_base_fill_active,
                CheckboxType::Alert => colors.text_alert_fill_active,
            }),
        }
    }

    fn hovered(&self, theme: &Theme, _is_checked: bool) -> Style {
        let colors = theme.palette();
        Style {
            background: Background::Color(ext.buttons_color),
            icon_color: colors.text_body,
            border: Border {
                radius: Radius::new(4.0),
                width: BORDER_WIDTH,
                color: colors.secondary,
            },
            text_color: None,
        }
    }

    fn disabled(&self, theme: &Theme, is_checked: bool) -> Style {
        let colors = theme.palette();
        Style {
            background: Background::Color(colors.buttons_color),
            icon_color: colors.text_body,
            border: Border {
                radius: CHECKBOX_BORDER_RADIUS.into(),
                width: if is_checked { BORDER_WIDTH } else { 0.0 },
            }
        }
    }
}