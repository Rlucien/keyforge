/**************************************************************************************************
 * @file types/icon.rs
 * @authors Lucien
 * @brief
 * @n 图标枚举类型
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
 * Declaration the FontIcon Enum
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub enum FontIcon {
    #[default]
    Logo,

    Close,
    Minimize,
    Maximize,

    // 菜单-文件
    File,
    New,
    Open,
    // 菜单栏-编辑
    Edit,
    Copy,
    Find,
    // 菜单栏-视图
    View,
    ZoomIn,
    ZoomOut,
    // 菜单栏-帮助
    Help,
    About,
    // 侧边栏
    Expand,
    Compact,
    Setting,
    // 侧边栏-首页
    Home,
    // 侧边栏-密钥管理
    KeyManage,

    ChevronDown,
}


/**************************************************************************************************
 * Realize the FontIcon Struct
**************************************************************************************************/
impl FontIcon {

    /**********************************************************************************************
     * Function: codepoint
     * Parameter:
     *    - self: 图标枚举类型
     * Return:
     *    - char: 返回图标对应的 Unicode 字符
     * Description: 获取 Lucide 字体图标对应的 Unicode 字符
    **********************************************************************************************/
    pub const fn codepoint(&self) -> char {
        match self {
            FontIcon::Logo => '\u{E158}',        // shield

            FontIcon::Close => '\u{E1B2}',       // x
            FontIcon::Minimize => '\u{E11C}',    // minus
            FontIcon::Maximize => '\u{E112}',    // maximize

            FontIcon::File => '\u{E0C0}',        // file
            FontIcon::New => '\u{E0CA}',         // file-plus
            FontIcon::Open => '\u{E247}',        // folder-open

            FontIcon::Edit => '\u{E1D3}',        // brush
            FontIcon::Copy => '\u{E225}',        // copy
            // FontIcon::Paste => '\u{E086}'     // clipboard-list
            FontIcon::Find => '\u{E151}',        // search

            FontIcon::View => '\u{E1A7}',        // view
            FontIcon::ZoomIn => '\u{E1B6}',      // zoom-in
            FontIcon::ZoomOut => '\u{E1B7}',     // zoom-out

            FontIcon::Help => '\u{E3BC}',        // hand-helping
            FontIcon::About => '\u{E0F9}',       // info

            FontIcon::Expand => '\u{E349}',      // circle-dot
            FontIcon::Compact => '\u{E34A}',      // circle-ellipsis

            FontIcon::Setting  => '\u{E154}',    // settings
            FontIcon::Home => '\u{E0F9}',        // house
            FontIcon::KeyManage => '\u{E4A7}',   // key-round

            FontIcon::ChevronDown => '\u{E06D}', // chevron-down
        }
    }
}
