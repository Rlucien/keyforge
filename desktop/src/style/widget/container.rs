/**************************************************************************************************
 * @file theme.rs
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
        container::{
            Catalog, Style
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
    type Class<'a> = ContainerType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class.appearance(self)
    }
}


/**************************************************************************************************
 * Enum ContainerType
**************************************************************************************************/ 
#[derive(Default)]
pub enum ContainerType {
    #[default]
    Standard,
    Round,
    Alert,
}


/**************************************************************************************************
 * Enum ContainerType Implement
**************************************************************************************************/ 
impl ContainerType {
    fn appearance(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            background: Some(match self {
                ContainerType::Standard => Background::Color(colors.card_base_fill_active),
                ContainerType::Round => Background::Color(colors.card_base_fill_active),
                ContainerType::Alert => Background::Color(colors.card_alert_fill_active),
            }),
            text_color: Some(match self {
                ContainerType::Standard => colors.text_base_fill_active,
                ContainerType::Round => colors.text_base_fill_active,
                ContainerType::Alert => colors.text_alert_fill_active,
            }),
            border: Border {
                radius: match self {
                    ContainerType::Standard => Radius::new(4.0),
                    ContainerType::Round => Radius::new(20.0),
                    ContainerType::Alert => Radius::new(4.0),
                },
                width: match self {
                    ContainerType::Standard => 1.0,
                    ContainerType::Round => 1.0,
                    ContainerType::Alert => 1.0,
                },
                color: match self {
                    ContainerType::Standard => colors.card_base_fill_active,
                    ContainerType::Round => colors.card_base_fill_active,
                    ContainerType::Alert => colors.card_alert_fill_active,
                },
            },
            shadow: match self {
                ContainerType::Standard => Shadow {
                    color: colors.card_base_fill_active,
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0,
            },
                ContainerType::Round => Shadow {
                    color: colors.card_base_fill_active,
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0,
                },
                ContainerType::Alert => Shadow {
                    color: colors.card_base_fill_active,
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0,
                },
            },
        }
    }
}