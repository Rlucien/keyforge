/**************************************************************************************************
 * @file app/view/sidebar.rs
 * @authors Lucien
 * @brief
 * @n 侧边栏组件，提供应用程序的导航菜单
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
use log;
use std::{sync::{Arc, Mutex}};
use iced::{
    Element, Length, Task,
    widget::{
        Space, Column,
    },
    alignment::Horizontal,
};
use serde::{Serialize, Deserialize};

/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::utils::{
    Configs,
    setting::ConfigSetting,
    window::ConfigWindow,
};
use crate::style::types::{
    icon::FontIcon,
    lang::UIText,
};
use crate::view::widget::item::{
        item_content,
        ItemGroup, Item,
};


/**************************************************************************************************
 * Sidebar Message
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub enum Message {
    #[default]
    None,
    
    PageSelected(UIText),
    SideModeToggle,
    SettingsToggle,

    // 侧边组和侧边项点击
    SideGroupToggled(UIText),
    SideItemSelected(UIText),

}


/**************************************************************************************************
 * Enum: SideMode
 * Parameter:
 *    - NA: NA
 * Return:
 *    - NA: NA
 * Description: 侧边栏显示模式
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug, Default)]
pub enum SideMode {
    // 紧凑模式：仅显示图标
    #[default]
    Compact,
    // 完整模式：显示图标和标签
    Full,
}




/**************************************************************************************************
 * Struct: Sidebar
 * Parameter:
 *    - full_width: Length - 完整模式下的宽度
 *    - height: Length - 高度
 *    - sidebar_mode: SideMode - 显示模式
 *    - groups: Vec<Group> - 菜单项分组
 *    - footer_groups: Vec<Group> - 底部菜单项分组
 * Return:
 *    - NA: NA
 * Description: 侧边栏组件结构体
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub struct Sidebar {
    cfg: Arc<Mutex<Configs>>,
    // active_tab: TabId,
    // sidebar_mode: SideMode,
    // full_width: Length,
    expand_btn: Item<Message>,
    side_groups: Vec<ItemGroup<Message>>,
    setting_btn: Item<Message>,
}


/**************************************************************************************************
 * Realize the Sidebar Struct
**************************************************************************************************/
impl Sidebar {

    /**********************************************************************************************
     * Function: Sidebar::new
     * Parameter:
     *    - cfg: 应用和窗口的配置
     * Return:
     *    - Result: 返回 Sidebar 实例
     * Description: 构造并初始化 Sidebar 实例
    **********************************************************************************************/
    pub fn new(cfg: &Arc<Mutex<Configs>>) -> Self {
        let expand_btn = Item {
            label: UIText::Expand,
            icon: Some(FontIcon::Expand),
            enabled: true,
            on_click: Some(Message::SideModeToggle),
            sub_items: None,
        };

        let side_groups = side_build();

        let setting_btn = Item {
            label: UIText::Settings,
            icon: Some(FontIcon::Setting),
            enabled: true,
            on_click: Some(Message::SettingsToggle),
            sub_items: None,
        };

        Self {
            cfg: cfg.clone(),
            // active_tab: TabId::Home,
            // sidebar_mode: SideMode::Compact,
            // full_width: 300.0.into(),
            side_groups,
            expand_btn,
            setting_btn,
        }
    }


    /**********************************************************************************************
     * Function: Sidebar::update
     * Parameter:
     *    - cfg: 应用和窗口的配置
     * Return:
     *    - Result: 返回 App 实例和初始化命令
     * Description: 构造并初始化 App 实例
    **********************************************************************************************/
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SideModeToggle => {
                if let Ok(mut config) = self.cfg.lock() {
                    // 切换侧边栏模式并同时修改side_width
                    match config.window.sidemode {
                SideMode::Compact => {
                    config.window.sidemode = SideMode::Full;
                    config.window.side_width = ConfigWindow::SIDE_FULL_INITIAL_WIDTH; // 使用常量定义的完整模式宽度
                },
                SideMode::Full => {
                    config.window.sidemode = SideMode::Compact;
                    config.window.side_width = ConfigWindow::SIDE_COMPACT_INITIAL_WIDTH; // 使用常量定义的紧凑模式宽度
                },
                    };
                    // 立即保存配置
                    config.clone().store();
                }
                Task::none()
            }
            Message::SettingsToggle => {
                Message::PageSelected(UIText::Settings);
                Task::none()
            }
            _ => {
                Task::none()
            }
        }
    }



    /**********************************************************************************************
     * Function: Sidebar::view
     * Parameter:
     *    - self: Sidebar 实例
     * Return:
     *    - Element<Message>: 侧边栏元素
     * Description: 渲染侧边栏
    **********************************************************************************************/
    pub fn view(&self) -> Element<Message> {
        // 一次性获取配置，避免频繁解锁
        let config = self.cfg.lock().unwrap();
        let ConfigSetting { language, .. } = config.setting;
        let ConfigWindow { side_width, sidemode, .. } = config.window;
        let item_height = 40.0;

        // 侧边栏模式切换按钮
        let sidemode_btn: Element<_> = item_content(
            self.expand_btn.icon.clone().unwrap_or_default(),
            self.expand_btn.label.get(language),
        )
            .height(item_height)
            .width(side_width)
            .on_press_maybe(self.expand_btn.on_click.clone())
            .into();

        // 侧边栏菜单组
        match sidemode {
            SideMode::Compact => {
                // 紧凑模式只显示图标
            }
            SideMode::Full => {
                // 完整模式显示图标和文本
            }
        }

        let main_groups: Vec<_> = self.side_groups.iter().map(|group| {
            // 获取菜单标题文本
            let txt = group.title.get(language);
            let icon = group.icon.clone().unwrap_or_default();

            // 共享的菜单配置
            let base_menu = item_content(
                icon,
                txt,
            )
                .height(item_height)
                .width(side_width);
            base_menu
                .on_press_maybe(Some(Message::SideGroupToggled(group.title.clone())))
                .into()

        }).collect();

        // 侧边栏设置按钮
        let settings_btn: Element<_> = item_content(
            self.setting_btn.icon.clone().unwrap_or_default(),
            self.setting_btn.label.get(language)
        )
            .height(item_height)
            .width(side_width)
            .on_press_maybe(self.setting_btn.on_click.clone())
            .into();

        // 拼合侧边栏
        let side_view = Column::new()
            .push(sidemode_btn)
            .push(Column::with_children(main_groups).width(Length::Shrink))
            .push(Space::new(Length::Fill, Length::Fill))
            .push(settings_btn)
            .height(Length::Fill)
            .width(side_width)
            .align_x(Horizontal::Left)
            .into();
        
        // 根据侧边栏模式显示
        side_view
    }
}




/**************************************************************************************************
 * Function: side_build
 * Parameter:
 *    - NA
 * Return:
 *    - Vec<ItemGroup<Message>>: 侧边栏菜单组列表
 * Description: 构建侧边栏菜单组
**************************************************************************************************/
fn side_build() -> Vec<ItemGroup<Message>> {
    vec![
        ItemGroup {
            title: UIText::Home,
            icon: Some(FontIcon::Home),
            expand: false,
            width: 100.0,
            items: vec![],
        },
        ItemGroup {
            title: UIText::KeyManage,
            icon: Some(FontIcon::KeyManage),
            expand: false,
            width: 100.0,
            items: vec![
                Item {
                    label: UIText::Copy,
                    icon: Some(FontIcon::Copy),
                    enabled: true,
                    on_click: Some(Message::SideItemSelected(UIText::Copy)),
                    sub_items: None,
                },
                Item {
                    label: UIText::Find,
                    icon: Some(FontIcon::Find),
                    enabled: true,
                    on_click: Some(Message::SideItemSelected(UIText::Find)),
                    sub_items: None,
                },
            ],
        },
    ]
}