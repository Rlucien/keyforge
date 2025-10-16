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
use serde::{Serialize, Deserialize};
use iced::{
    color,
    theme::{
        palette::{self, Extended},
        Palette,
    },
};

/**************************************************************************************************
 * @n custom theme struct
**************************************************************************************************/
// #[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug, Default)]
#[derive(Clone, Debug)]
pub struct Theme {
    palette: Palette,
    extended: palette::Extended,
}


/**************************************************************************************************
  * @n custom theme implementation
**************************************************************************************************/
impl Theme {
    // Returns the [`Palette`] of the [`Theme`].
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    // Returns the [`palette::Extended`] of the [`Theme`].
    pub fn extended_palette(&self) -> &palette::Extended {
        &self.extended
    }
}


/**************************************************************************************************
  * @n default theme implementation
**************************************************************************************************/
impl Default for Theme {
    fn default() -> Self {
        let palette = Palette {
            background: color!(0x1B1F22),
            text: color!(0xDFE2E6),
            primary: color!(0x79B8FF),
            success: color!(0x34CC57),
            danger: color!(0x79B8FF),
        };
        let extended = Extended::generate(palette);

        Self { palette, extended }
    }
}
