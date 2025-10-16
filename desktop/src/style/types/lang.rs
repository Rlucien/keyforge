/**************************************************************************************************
 * @file lang.rs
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




/**************************************************************************************************
 * Declaration the APP Struct
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug, Default)]
pub enum Language {
    #[default]
    English,
    Chinese,
}


/**************************************************************************************************
 * Realize the APP Struct
**************************************************************************************************/
impl Language {
    /**********************************************************************************************
     * Enum: Language
     * Parameter:
     *    - NA: NA
     * Return:
     *    - NA: NA
     * Description: 应用程序支持的语言类型
    ***********************************************************************************************/
    pub const fn name(&self) -> &str {
        match self {
            Language::English => "English",
            Language::Chinese => "中文",
        }
    }
}


/**************************************************************************************************
 * Declaration the APP Struct
**************************************************************************************************/
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub enum UIText {
    // App 
    #[default]
    Title,

    // MenuBar Command
    Minimize,
    Maximize,
    // Restore,
    Close,

    // MenuBar menu
    File,
    New,
    Open,
    Edit,
    Copy,
    Find,
    View,
    ZoomIn,
    ZoomOut,
    Tools,
    Help,
    About,
   
    // Sidebar Table
    Expand,
    Home,
    KeyManage,
    Certificate,
    Symmetric,
    Asymmetric,
    Digest,
    Settings,
}


/**************************************************************************************************
 * Realize the APP Struct
**************************************************************************************************/
impl UIText {
    /**********************************************************************************************
     * Enum: en
     * Parameter:
     *    - self: UIText 实例
     * Return:
     *    - &str: UIText 实例的英文文本
     * Description: 获取 UIText 实例的英文文本
    ***********************************************************************************************/
    pub const fn en(&self) -> &str {
        match self {
            // App
            UIText::Title => "eCipher Tool",

            // MenuBar Name
            UIText::Minimize=> "Minimize",
            UIText::Maximize=> "Maximize",
            // UIText::Restore=> "Restore",
            UIText::Close=> "Close",

            UIText::File => "File",
            UIText::New => "New",
            UIText::Open => "Open",

            UIText::Edit => "Edit",
            UIText::Copy => "Copy",
            UIText::Find => "Find",

            UIText::View => "View",
            UIText::ZoomIn => "ZoomIn",
            UIText::ZoomOut => "ZoomOut",

            UIText::Tools => "Tools",
            UIText::Help => "Help",
            UIText::About => "About",
            
            /* Sidebar items */
            UIText::Expand => "Expand",
            UIText::Home => "Home",
            UIText::KeyManage => "KeyManage",
            UIText::Certificate => "Certificate",
            UIText::Symmetric => "Symmetric",
            UIText::Asymmetric => "Asymmetric",
            UIText::Digest => "Digest",
            UIText::Settings => "Settings",

            // _ => "Unknown",
        }
    }

    /**********************************************************************************************
     * Enum: zh
     * Parameter:
     *    - self: UIText 实例
     * Return:
     *    - &str: UIText 实例的英文文本
     * Description: 获取 UIText 实例的中文文本
    ***********************************************************************************************/
    pub const fn zh(&self) -> &str {
        match self {
            // App
            UIText::Title => "密钥管理工具",

            // MenuBar Name
            UIText::Minimize=> "最小化",
            UIText::Maximize=> "最大化",
            // UIText::Restore=> "还原",
            UIText::Close=> "关闭",

            UIText::File => "文件",
            UIText::Open => "打开",
            UIText::New => "新建",

            UIText::Edit => "编辑",
            UIText::Copy => "复制",
            UIText::Find => "查找",

            UIText::View => "视图",
            UIText::ZoomIn => "放大",
            UIText::ZoomOut => "缩小",

            UIText::Tools => "工具",
            UIText::Help => "帮助",
            UIText::About => "关于",

            // Sidebar items
            UIText::Expand => "展开",
            UIText::Home => "主页",
            UIText::KeyManage => "密钥管理",
            UIText::Certificate => "证书管理",
            UIText::Symmetric => "对称算法",
            UIText::Asymmetric => "非对称算法",
            UIText::Digest => "摘要算法",
            UIText::Settings => "设置",

            // _ => "未知",
        }
    }
    
    /**********************************************************************************************
     * Enum: get
     * Parameter:
     *    - self: UIText 实例
     *    - language: 语言类型
     * Return:
     *    - &str: UIText 实例的文本
     * Description: 根据语言类型获取 UIText 实例的文本
    ***********************************************************************************************/
    pub const fn get(&self, language: Language) -> &str {
        match language {
            Language::English => self.en(),
            Language::Chinese => self.zh(),
        }
    }
}
