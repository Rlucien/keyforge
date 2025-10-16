/**************************************************************************************************
 * @file app/view/menubar.rs
 * @authors Lucien
 * @brief
 * @n 菜单栏组件，提供应用程序的顶部导航和功能操作
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
***************************************************************************************************/




/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use log;
use std::{sync::{Arc, Mutex}};
use iced::{
    Element, Length, Task,
    widget::{
        Space, mouse_area, Row,
    },
    alignment::Vertical,
};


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
        item_icon, item_label,
        ItemGroup, Item,
};



/**************************************************************************************************
 * Application Message
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub enum Message {
    #[default]
    None,
    CommandMinimize,
    CommandMaximize,
    CommandClose,

    // 菜单栏拖动
    CommandDragStarted,
    CommandDragEnded,

    // 菜单组和菜单项点击
    MenuGroupToggled(UIText),
    MenuItemSelected(UIText),
}


/**************************************************************************************************
 * Declaration App Struct
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub struct Menubar {
    cfg: Arc<Mutex<Configs>>,
    logo: Item<Message>,
    menus: Vec<ItemGroup<Message>>,
    commands: Vec<Item<Message>>,
}


/**************************************************************************************************
 * Realize the Menubar Struct
**************************************************************************************************/
impl Menubar {

    /**********************************************************************************************
     * Function: Menubar::new
     * Parameter:
     *    - self: Menubar 实例
     * Return:
     *    - Self: Menubar 实例
     * Description: 创建 Menubar 实例
    **********************************************************************************************/
    pub fn new(cfg: &Arc<Mutex<Configs>>) -> Self {
        let logo = Item {
            label: UIText::Title,
            icon: Some(FontIcon::Logo),
            enabled: true,
            on_click: None,
            sub_items: None,
        };
        let menus = menus_build();
        let commands = vec![
            Item {
                label: UIText::Minimize,
                icon: Some(FontIcon::Minimize),
                enabled: true,
                on_click: Some(Message::CommandMinimize),
                sub_items: None,
            },
            Item {
                label: UIText::Maximize,
                icon: Some(FontIcon::Maximize),
                enabled: true,
                on_click: Some(Message::CommandMaximize),
                sub_items: None,
            },
            Item {
                label: UIText::Close,
                icon: Some(FontIcon::Close),
                enabled: true,
                on_click: Some(Message::CommandClose),   
                sub_items: None,
            },
        ];
        Self {cfg: cfg.clone(), logo, menus, commands}
    }


    /**********************************************************************************************
     * Function: Menubar::update
     * Parameter:
     *    - self: Menubar 实例
     *    - message: Message 实例
     * Return:
     *    - Task<Message>: 产生消息任务
     * Description: 处理菜单栏消息
    **********************************************************************************************/
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // 窗口控制命令
            Message::CommandClose | Message::CommandMinimize | Message::CommandMaximize => {
                Task::none()
            },

            Message::CommandDragStarted | Message::CommandDragEnded => {
                Task::none()
            },
            
            // 菜单项点击处理
            Message::MenuGroupToggled(item) => {

                // 切换菜单展开状态
                self.menus.iter_mut().for_each(|menu| {
                    if menu.title == item {
                        menu.expand = !menu.expand;
                    } else {
                        menu.expand = false;
                    }
                });
                Task::none()
            },

            // 菜单项点击处理
            Message::MenuItemSelected(item) => {
                // 先处理点击逻辑，再更新状态
                match item {
                    UIText::New => {
                        log::info!("New");
                    },
                    UIText::Open => {
                        log::info!("Open");
                    },   
                    _ => {
                        log::info!("Null");
                    }
                }

                Task::none()
            }
            _ => {
                Task::none()
            }
        }
    }


    /**********************************************************************************************
     * Function: Menubar::view
     * Parameter:
     *    - self: Menubar 实例
     * Return:
     *    - Element<Message>: 菜单栏元素
     * Description: 渲染菜单栏
    **********************************************************************************************/
    pub fn view(&self) -> Element<Message> {
        // 一次性获取配置，避免频繁解锁
        let config = self.cfg.lock().unwrap();
        let ConfigSetting { theme, language, .. } = config.setting;
        let ConfigWindow { header_height, .. } = config.window;

        
        // Logo 图标
        let main_logo: Element<_> = item_icon(self.logo.icon.clone().unwrap_or_default())
            .height(header_height)
            .width(header_height)
            .on_press_maybe(self.logo.on_click.clone())
            .into();

        // 主菜单项
        let main_menus = self.menus.iter().map(|menu| {
            // 获取菜单标题文本
            let txt = menu.title.get(language);
            
            // 共享的菜单配置
            let base_menu = item_label(txt)
                .height(header_height)
                .width(menu.width);

            base_menu
                .on_press(Message::MenuGroupToggled(menu.title.clone()))
                .into()
        });

        // 窗口控制按钮
        let main_cmds = self.commands.iter().map(|cmd| {
            item_icon(cmd.icon.clone().unwrap_or_default())
                .height(header_height)
                .width(header_height)
                .on_press_maybe(cmd.on_click.clone())
                .into()
        });

        // 定义拖动区域
        let drag_area = mouse_area(
            // 纵向也必须撑满，否则高度为零，无法拖拽
            mouse_area(Space::new(Length::Fill, Length::Fill))
        )
            .on_press(Message::CommandDragStarted);

        // 拼合窗口
        let menu_view = Row::new()
            .push(main_logo)
            .push(Row::with_children(main_menus).width(Length::Shrink))
            .push(drag_area)
            .push(Row::with_children(main_cmds).width(Length::Shrink))
            .height(header_height)
            .width(Length::Fill)
            .align_y(Vertical::Center)
            .into();

        // 此处直接返回菜单栏元素，下拉菜单在App中渲染
        menu_view
    }

}


/**************************************************************************************************
 * Function: menus_build
 * Parameter:
 *    - NA
 * Return:
 *    - Vec<ItemGroup<Message>>: 菜单栏菜单组列表
 * Description: 构建菜单栏菜单组
**************************************************************************************************/
fn menus_build() -> Vec<ItemGroup<Message>> {
    vec![
        ItemGroup {
            title: UIText::File,
            icon: Some(FontIcon::File),
            expand: false,
            width: 100.0,
            items: vec![
                Item {
                    label: UIText::New,
                    icon: Some(FontIcon::New),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::New)),
                    sub_items: None,
                },
                Item {
                    label: UIText::Open,
                    icon: Some(FontIcon::Open),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::Open)),
                    sub_items: None,
                },
            ],
        },
        ItemGroup {
            title: UIText::Edit,
            icon: Some(FontIcon::Edit),
            expand: false,
            width: 100.0,
            items: vec![
                Item {
                    label: UIText::Copy,
                    icon: Some(FontIcon::Copy),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::Copy)),
                    sub_items: None,
                },
                Item {
                    label: UIText::Find,
                    icon: Some(FontIcon::Find),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::Find)),
                    sub_items: None,
                },
            ],
        },
        ItemGroup {
            title: UIText::View,
            icon: Some(FontIcon::View),
            expand: false,
            width: 100.0,
            items: vec![
                Item {
                    label: UIText::ZoomIn,
                    icon: Some(FontIcon::ZoomIn),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::ZoomIn)),
                    sub_items: None,
                },
                Item {
                    label: UIText::ZoomOut,
                    icon: Some(FontIcon::ZoomOut),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::ZoomOut)),
                    sub_items: None,
                },
            ],
        },
        ItemGroup {
            title: UIText::Help,
            icon: Some(FontIcon::Help),
            expand: false,
            width: 100.0,
            items: vec![
                Item {
                    label: UIText::About,
                    icon: Some(FontIcon::About),
                    enabled: true,
                    on_click: Some(Message::MenuItemSelected(UIText::About)),
                    sub_items: None,
                },
            ],
        },
    ]
}