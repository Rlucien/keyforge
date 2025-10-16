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
    Border, Shadow, Vector, Background,
    border::Radius,
    widget::{
        button::{Catalog, Status, Style}
    },
};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::{
    theme::Theme,
};


/**************************************************************************************************
 * Implement Catalog for Theme
**************************************************************************************************/
impl Catalog for Theme {
    type Class<'a> = ButtonType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        match status {
            Status::Active => class.active(self),
            Status::Pressed => class.pressed(self),
            Status::Hovered => class.hovered(self),
            Status::Disabled => class.disabled(self),
        }
    }
}


/**************************************************************************************************
 * Enum ButtonType
**************************************************************************************************/ 
#[derive(Default)]
pub enum ButtonType {
    #[default]
    Standard,
    Round,
    Alert,
}


/**************************************************************************************************
 * Enum ButtonType Implement
**************************************************************************************************/ 
impl ButtonType {

    /**********************************************************************************************
     * Function: active
     * Parameter:
     *    - self: ButtonType 实例
     *    - theme: Theme 实例
     * Return:
     *    - Style: 按钮样式
     * Description: 获取按钮的激活样式
    **********************************************************************************************/
    fn active(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            background: Some(match self {
                ButtonType::Standard => Background::Color(colors.button_base_fill_active),
                ButtonType::Round => Background::Color(colors.button_base_fill_active),
                ButtonType::Alert => Background::Color(colors.button_alert_fill_active),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Standard => Radius::new(4.0),
                    ButtonType::Round => Radius::new(20.0),
                    ButtonType::Alert => Radius::new(4.0),
                },
                width: match self {
                    ButtonType::Standard => 0.0,
                    ButtonType::Round => 0.0,
                    ButtonType::Alert => 1.0,
                },
                color: match self {
                    ButtonType::Standard => colors.button_base_border_active,
                    ButtonType::Round => colors.button_base_border_active,
                    ButtonType::Alert => colors.button_alert_border_active,
                },
            },
            text_color: match self {
                ButtonType::Standard => colors.text_base_fill_active,
                ButtonType::Round => colors.text_base_fill_active,
                ButtonType::Alert => colors.text_alert_fill_active,
            },
            shadow: match self {
                ButtonType::Standard => Shadow {
                    color: colors.button_base_fill_active, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Round => Shadow {
                    color: colors.button_base_fill_active, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Alert => Shadow {
                    color: colors.button_alert_fill_active, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
            },
        }
    }

    /**********************************************************************************************
     * Function: pressed
     * Parameter:
     *    - self: ButtonType 实例
     *    - theme: Theme 实例
     * Return:
     *    - Style: 按钮样式
     * Description: 获取按钮的按下样式
    **********************************************************************************************/
    fn pressed(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            background: Some(match self {
                ButtonType::Standard => Background::Color(colors.button_base_fill_pressed),
                ButtonType::Round => Background::Color(colors.button_base_fill_pressed),
                ButtonType::Alert => Background::Color(colors.button_alert_fill_pressed),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Standard => Radius::new(4.0),
                    ButtonType::Round => Radius::new(20.0),
                    ButtonType::Alert => Radius::new(4.0),
                },
                width: match self {
                    ButtonType::Standard => 0.0,
                    ButtonType::Round => 0.0,
                    ButtonType::Alert => 1.0,
                },
                color: match self {
                    ButtonType::Standard => colors.button_base_border_pressed,
                    ButtonType::Round => colors.button_base_border_pressed,
                    ButtonType::Alert => colors.button_alert_border_pressed,
                },
            },
            text_color: match self {
                ButtonType::Standard => colors.text_base_fill_pressed,
                ButtonType::Round => colors.text_base_fill_pressed,
                ButtonType::Alert => colors.text_alert_fill_pressed,
            },
            shadow: match self {
                ButtonType::Standard => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Round => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Alert => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
            },
        }
    }

    /**********************************************************************************************
     * Function: hovered
     * Parameter:
     *    - self: ButtonType 实例
     *    - theme: Theme 实例
     * Return:
     *    - Style: 按钮样式
     * Description: 获取按钮的悬浮样式
    **********************************************************************************************/
    fn hovered(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            background: Some(match self {
                ButtonType::Standard => Background::Color(colors.button_base_fill_hovered),
                ButtonType::Round => Background::Color(colors.button_base_fill_hovered),
                ButtonType::Alert => Background::Color(colors.button_alert_fill_pressed),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Standard => Radius::new(4.0),
                    ButtonType::Round => Radius::new(20.0),
                    ButtonType::Alert => Radius::new(4.0),
                },
                width: match self {
                    ButtonType::Standard => 0.0,
                    ButtonType::Round => 0.0,
                    ButtonType::Alert => 1.0,
                },
                color: match self {
                    ButtonType::Standard => colors.button_base_border_hovered,
                    ButtonType::Round => colors.button_base_border_hovered,
                    ButtonType::Alert => colors.button_alert_border_hovered,
                },
            },
            text_color: match self {
                ButtonType::Standard => colors.text_base_fill_hovered,
                ButtonType::Round => colors.text_base_fill_hovered,
                ButtonType::Alert => colors.text_alert_fill_hovered,
            },
            shadow: match self {
                ButtonType::Standard => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Round => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Alert => Shadow {
                    color: colors.button_base_fill_pressed, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
            },
        }
    }

    /**********************************************************************************************
     * Function: disabled
     * Parameter:
     *    - self: ButtonType 实例
     *    - theme: Theme 实例
     * Return:
     *    - Style: 按钮样式
     * Description: 获取按钮的禁用样式
    **********************************************************************************************/
    fn disabled(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            background: Some(match self {
                ButtonType::Standard => Background::Color(colors.button_base_fill_disabled),
                ButtonType::Round => Background::Color(colors.button_base_fill_disabled),
                ButtonType::Alert => Background::Color(colors.button_alert_fill_disabled),
            }),
            border: Border {
                radius: match self {
                    ButtonType::Standard => Radius::new(4.0),
                    ButtonType::Round => Radius::new(20.0),
                    ButtonType::Alert => Radius::new(4.0),
                },
                width: match self {
                    ButtonType::Standard => 0.0,
                    ButtonType::Round => 0.0,
                    ButtonType::Alert => 1.0,
                },
                color: match self {
                    ButtonType::Standard => colors.button_base_border_disabled,
                    ButtonType::Round => colors.button_base_border_disabled,
                    ButtonType::Alert => colors.button_alert_border_disabled,
                },
            },
            text_color: match self {
                ButtonType::Standard => colors.text_base_fill_disabled,
                ButtonType::Round => colors.text_base_fill_disabled,
                ButtonType::Alert => colors.text_alert_fill_disabled,
            },
            shadow: match self {
                ButtonType::Standard => Shadow {
                    color: colors.button_base_fill_disabled, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Round => Shadow {
                    color: colors.button_base_fill_disabled, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
                ButtonType::Alert => Shadow {
                    color: colors.button_base_fill_disabled, 
                    offset: Vector::new(3.0, 2.0),
                    blur_radius: 4.0, 
                },
            },
        }
    }
}