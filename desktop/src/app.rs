/**************************************************************************************************
 * @file app.rs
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
****************************************************************/



/**************************************************************************************************
 * @n Import External Packages
**************************************************************************************************/
use std::sync::{Arc, Mutex};
use iced::{
    Length, Point, Size, Subscription, Task,
    widget::{
        container, Column, Row
    },
    window::{self, Id}, 
    Element, Event, 
};

/**************************************************************************************************
 * @n Import Internal Packages
**************************************************************************************************/
use crate::utils::{
    Configs,
    configuration::{PositionTuple, SizeTuple, Configuration},
};
use crate::style::theme::Theme;
use crate::style::types::lang::{Language, UIText};
use crate::view::{
    widget::item::pane,
    menubar::{self, Menubar},
    sidebar::{self, Sidebar}, 
    body::{self, Body}, 
    statusbar::{self, Statusbar},
};


/**************************************************************************************************
 * Application Message
**************************************************************************************************/
#[derive(Debug, Clone)]
pub enum Message {
    WindowId(Option<Id>),
    WindowQuit,
    WindowFocused,
    WindowMoved(f32, f32),
    WindowResized(f32, f32),

    ThemeChanged(Theme),
    LanguageChanged(Language),

    // Messages from the sub views.
    MenubarMessage(menubar::Message),
    SidebarMessage(sidebar::Message),
    BodyMessage(body::Message),
    StatusbarMessage(statusbar::Message),
}


/**************************************************************************************************
 * Declaration App Struct
**************************************************************************************************/
#[derive(Debug, Clone)]
pub struct App{
    // 应用共享状态
    theme: Theme,
    pub cfg: Arc<Mutex<Configs>>,
    pub main_id: Option<Id>,

    // 各组件状态
    pub menubar: Menubar,
    pub sidebar: Sidebar,
    pub body: Body,
    pub statusbar: Statusbar,
}


/**************************************************************************************************
 * Realize the default of App Struct
**************************************************************************************************/
impl Default for App {
    fn default() -> Self {
        let cfg = Arc::new(Mutex::new(Configs::default()));

        Self {
            cfg,
            theme: Theme::default(),
            main_id: None,
            menubar: Menubar::default(),
            sidebar: Sidebar::default(),
            body: Body::default(),
            statusbar: Statusbar::default(),
        }
    }
}


/**************************************************************************************************
 * Realize the APP Struct
**************************************************************************************************/
impl App {

    /**********************************************************************************************
     * Function: App::new
     * Parameter:
     *    - cfg: 应用和窗口的配置
     * Return:
     *    - Result: 返回 App 实例和初始化命令
     * Description: 构造并初始化 App 实例
    **********************************************************************************************/
    pub fn new(cfg: &Arc<Mutex<Configs>>) -> (Self, Task<Message>) {
        let app = Self {
            main_id: None,                  // 与 main.rs中 app_settings.id 是不同类型
            theme: Theme::default(),
            cfg: cfg.clone(),               // Configuration 

            menubar: Menubar::new(&cfg),
            sidebar: Sidebar::new(&cfg),
            body: Body::new(&cfg),
            statusbar: Statusbar::new(&cfg),
        };

        let commands = Task::batch(vec![
            window::get_latest().map(Message::WindowId)
        ]);

        (app, commands)
    }


    /**********************************************************************************************
     * Function: App::title
     * Parameter:
     *    - self: App 实例
     * Return:
     *    - String: 应用标题
     * Description: 获取应用标题
    **********************************************************************************************/
    pub fn title(&self) -> String {
        UIText::Title.get(self.cfg.lock().unwrap().window.language).to_string()
    }


    /**********************************************************************************************
     * Function: App::theme
     * Parameter:
     *    - self: App 实例
     * Return:
     *    - iced::Theme: 应用主题
     * Description: 获取应用主题
    **********************************************************************************************/
    pub fn theme(&self) -> Theme {
        // // 使用缓存的主题值，避免频繁获取锁和类型转换
        self.theme.clone()
        // self.cfg.lock().unwrap().setting.theme
    }


    /**********************************************************************************************
     * Function: App::scale_factor
     * Parameter:
     *    - self: App 实例
     * Return:
     *    - f64: 应用缩放因子
     * Description: 获取应用缩放因子
    **********************************************************************************************/
    pub fn scale_factor(&self) -> f64 {
        self.cfg.lock().unwrap().window.scale_factor
    }


    /**********************************************************************************************
     * Function: App::update
     * Parameter:
     *    - self: App 实例
     *    - message: 消息
     * Return:
     *    - Task<Message>: 命令任务
     * Description: 更新应用状态
     *    - 处理窗口关闭、焦点变化、位置/大小变化、主题/语言变化等消息
     *    - 更新各组件状态
     *    - 返回命令任务，用于触发 UI 更新
    **********************************************************************************************/
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // 获取窗口 ID
            Message::WindowId(id) => {
                self.main_id = id;
            }
            // 窗口关闭请求
            Message::WindowQuit => {
                if let Ok(config) = self.cfg.lock() {
                    config.clone().store();
                }
                log::error!("====== 程序退出 ======");
                return window::close(self.main_id.unwrap_or_else(Id::unique));
            }
            // 窗口获得焦点
            Message::WindowFocused => {
                
            }
            // 窗口位置变化
            Message::WindowMoved(x, y) => {
                // 更新ctx中的窗口位置并立即保存
                if let Ok(mut config) = self.cfg.lock() {
                    config.window.position = PositionTuple(x, y);
                    config.clone().store();
                }
            }
            // 修改窗口大小
            Message::WindowResized(width, height) => {
                // 更新ctx中的窗口大小并立即保存
                if let Ok(mut config) = self.cfg.lock() {
                    config.window.size = SizeTuple(width, height);
                    config.clone().store();
                }
            }
            // 主题切换
            Message::ThemeChanged(theme) => {
                // 更新配置中的主题并立即保存
                // if let Ok(mut config) = self.cfg.lock() {
                //     config.setting.theme = theme;
                //     // config.clone().store();
                // }
                self.theme = theme;
            }
            // 语言切换
            Message::LanguageChanged(language) => {
                // 更新ctx中的语言设置并立即保存
                if let Ok(mut config) = self.cfg.lock() {
                    config.window.language = language;
                    config.clone().store();
                }
            }
            // 菜单栏消息
            Message::MenubarMessage(message) => {
                match message {
                    menubar::Message::CommandClose => {
                        return Task::done(Message::WindowQuit);
                    }
                    menubar::Message::CommandMinimize => {
                        return window::minimize(self.main_id.unwrap_or_else(Id::unique), true)
                    }
                    menubar::Message::CommandMaximize => {
                        return window::toggle_maximize(self.main_id.unwrap_or_else(Id::unique));
                    }
                    menubar::Message::CommandDragStarted => {
                        // 这里调用 window::drag 实现窗口拖动
                        return window::drag(self.main_id.unwrap_or_else(Id::unique));
                    }
                    menubar::Message::CommandDragEnded => {
                        return Task::none()
                    }
                    _ => {
                        return self.menubar.update(message).map(Message::MenubarMessage);
                    }
                }
            }
            // 侧边栏消息
            Message::SidebarMessage(message) => {
                return self.sidebar.update(message.clone()).map(Message::SidebarMessage);
            }
            // 主体消息
            Message::BodyMessage(message) => {
                return self.body.update(message.clone()).map(Message::BodyMessage);
            }
            // 状态栏消息
            Message::StatusbarMessage(message) => {
                return self.statusbar.update(message.clone()).map(Message::StatusbarMessage);
            }
        }
        Task::none()
    }


    /**********************************************************************************************
     * Function: App::subscription
     * Parameter:
     *    - self: App 实例
     * Return:
     *    - Subscription<Message>: 应用订阅
     * Description: 获取应用订阅
    **********************************************************************************************/
    pub fn subscription(&self) -> Subscription<Message> {
        // 窗口 ID 值
  
        // 窗口动作事件
        iced::event::listen_with(|event, _, _| match event {
            Event::Window(window::Event::Focused) => Some(Message::WindowFocused),
            Event::Window(window::Event::Moved(Point { x, y })) => Some(Message::WindowMoved(x, y)),
            Event::Window(window::Event::Resized(Size { width, height })) => {
                Some(Message::WindowResized(width, height))
            }
            Event::Window(window::Event::CloseRequested) => Some(Message::WindowQuit),
            _ => None,
        })

        // 合并所有窗口事件订阅
        // Subscription::batch(vec![id_sub, quit_sub])
    }


    /**********************************************************************************************
     * Function: App::view
     * Parameter:
     *    - self: App 实例
     * Return:
     *    - Element<Message>: 应用视图
     * Description: 获取应用视图，构建应用的整体布局结构
    **********************************************************************************************/
    pub fn view(&self) -> Element<Message> {
        // 安全获取配置，使用默认值作为备选
        let (sidebar_width, menubar_height, statusbar_height, body_height) = {
            if let Ok(cfg) = self.cfg.lock() {
                (
                    cfg.window.side_width,
                    cfg.window.header_height,
                    cfg.window.footer_height,
                    (cfg.window.size.1 - cfg.window.header_height - cfg.window.footer_height).max(0.0)
                )
            } else {
                // 配置获取失败时使用默认值
                (
                    Configuration::SIDE_FULL_INITIAL_WIDTH,
                    Configuration::HEADER_INITIAL_HEIGHT,
                    Configuration::FOOTER_INITIAL_HEIGHT,
                    (Configuration::WINDOW_INITIAL_HEIGHT
                        - Configuration::HEADER_INITIAL_HEIGHT
                        - Configuration::FOOTER_INITIAL_HEIGHT
                    ).max(0.0)
                )
            }
        };

        // 构建主界面布局
        let main_content = container(
            Column::new()
                .push(
                    pane(self.menubar.view().map(Message::MenubarMessage), 
                    Length::Fill, 
                    Length::Fixed(menubar_height)))
                .push(
                    Row::new()
                        .push(
                            pane(self.sidebar.view().map(Message::SidebarMessage), 
                            Length::Fixed(sidebar_width), 
                            Length::Fixed(body_height)))
                        .push(
                            pane(self.body.view().map(Message::BodyMessage), 
                            Length::Fill, 
                            Length::Fixed(body_height)))
                        .spacing(2),
                )
                .push(
                    pane(self.statusbar.view().map(Message::StatusbarMessage), 
                    Length::Fill, 
                    Length::Fixed(statusbar_height)))
                .spacing(2),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        main_content
    }
}





