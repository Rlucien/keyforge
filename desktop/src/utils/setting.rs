/**************************************************************************************************
 * @file config/setting.rs
 * @authors Lucien
 * @brief
 * @n 
 * @n 
 * @n 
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


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::style::theme::Theme;
use crate::style::types::lang::Language;
use crate::utils::APP_NAME_LOWERCASE;


/**************************************************************************************************
 * Declaration the ConfigSetting Struct
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug)]
pub struct ConfigSetting {
    
    pub language: Language,
    // pub notifications: Notifications,
    // Theme should be last in order to deserialize as a table properly
    pub theme: Theme,
    
}


/**************************************************************************************************
 * Implementation the ConfigSetting Struct
**************************************************************************************************/
impl ConfigSetting {

    /**********************************************************************************************
     * 常量定义
    **********************************************************************************************/
    const SETTING_FILE_NAME: &'static str = "settings";

    /**********************************************************************************************
     * load: 加载配置文件
    **********************************************************************************************/
    pub fn load() -> Self {
        confy::load::<ConfigSetting>(
            APP_NAME_LOWERCASE, 
            Self::SETTING_FILE_NAME
        )
            .unwrap_or_else(|err| {
                eprintln!("Failed to load window config: {}", err);
                // Try to save default config
                if let Err(store_err) = confy::store(
                    APP_NAME_LOWERCASE, 
                    Self::SETTING_FILE_NAME, 
                    ConfigSetting::default()
                ) {
                    eprintln!("Failed to store default window config: {}", store_err);
                }
                ConfigSetting::default()
            })
    }


    /**********************************************************************************************
     * store: 保存配置文件
    **********************************************************************************************/
    pub fn store(self) {
        if let Err(err) = confy::store(
            APP_NAME_LOWERCASE, 
            Self::SETTING_FILE_NAME, self
        ) {
            eprintln!("Failed to store window config: {}", err);
        }
    }
}



/**************************************************************************************************
 * ConfigSetting 默认实现
**************************************************************************************************/
impl Default for ConfigSetting {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            language: Language::English,
        }
    }
}