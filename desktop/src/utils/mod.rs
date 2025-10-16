/**************************************************************************************************
 * @file config/mod.rs
 * @authors Lucien
 * @brief
 * @n This module handles application configuration management, including loading, saving.
 * @n setting: handles theme, language, and sidebar mode configurations.
 * @n window: handles window size and position configurations.
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
**************************************************************************************************/


pub mod window;
pub mod setting;


/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use std::{
    sync::LazyLock,
    path::PathBuf,
};
// use sqlx::{
//     SqlitePool,
//     SqlitePoolOptions,
// };


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::utils::{
    window::ConfigWindow, 
    setting::ConfigSetting,
};


/**************************************************************************************************
 * Global Static Configurations
**************************************************************************************************/
pub static CONFIGS: LazyLock<Configs> = LazyLock::new(Configs::load);
pub const APP_NAME_LOWERCASE: &str = "ecipher";


/**************************************************************************************************
 * Configs Struct
**************************************************************************************************/
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Configs {
    pub setting: ConfigSetting,
    pub window: ConfigWindow,
}


/**************************************************************************************************
 * Declaration Configs Struct
**************************************************************************************************/
impl Configs {

    /**************************************************************************************************
     * Function: load
     * Parameter:
     *    - NA: NA
     * Return:
     *    - Self: 返回配置 Configs
     * Description: 加载配置文件
    **************************************************************************************************/
    pub fn load() -> Self {
        Configs {
            setting: ConfigSetting::load(),
            window: ConfigWindow::load(),
        }
    }


    /**************************************************************************************************
     * Function: store
     * Parameter:
     *    - self: 传入配置 Configs
     * Return:
     *    - NA: NA
     * Description: 保存配置文件
    **************************************************************************************************/
    pub fn store(self) {
        self.setting.store();
        self.window.store();
    }
}

