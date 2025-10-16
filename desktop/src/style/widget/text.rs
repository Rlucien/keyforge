

/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use iced::{
    widget::text::{
        Catalog, Style
    },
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
    type Class<'a> = TextType;

    fn default<'a>() -> Self::Class<'a> {
        Self::Class::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        class.appearance(self)
    }
}


/**************************************************************************************************
 * Enum ButtonType
**************************************************************************************************/
#[derive(Default)]
pub enum TextType {
    #[default]
    Standard,
    Round,
    Alert,
}


/**************************************************************************************************
 * Enum TextType Implement
**************************************************************************************************/ 
impl TextType {
    fn appearance(&self, theme: &Theme) -> Style {
        let colors = theme.palette();
        Style {
            color: Some(match self {
                TextType::Standard => colors.text_base_fill_active,
                TextType::Round => colors.text_base_fill_active,
                TextType::Alert => colors.text_alert_fill_active,
            }),
        }
    }
}