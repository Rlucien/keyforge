/**************************************************************************************************
 * @file app/view/body.rs
 * @authors Lucien
 * @brief
 * @n 主体内容组件，负责显示应用程序的主要内容
 * 
 * @version 0.1.0
 * @date 2025-06-24
 * 
 * @copyright
 * @n Copyright (c) 2021 by Loyss Studio., Division All rights reserved.
 * @n http://www.loyss.cn
 * 
**************************************************************************************************/

// 导入外部库
use std::sync::{Arc, Mutex};
use iced::{
    Element, Length, Task,
    widget::{container, text}
};


// 导入内部模块
use crate::style::theme::Theme;
use crate::utils::Configs;

/**************************************************************************************************
 * Body Message
**************************************************************************************************/
#[derive(Debug, Clone)]
pub enum Message {

}

#[derive(Debug, Clone, Default)]
pub enum TabId {
    #[default]
    Home,
    Info,
    Stats,
}



/**************************************************************************************************
 * Body Struct
 * Parameter:
 *    - None
 * Return:
 *    - NA: NA
 * Description: 主体内容组件结构体，负责显示应用程序的主要内容区域
**************************************************************************************************/
#[derive(Debug, Clone, Default)]
pub struct Body {
    cfg: Arc<Mutex<Configs>>,
}

impl Body {
    /// 创建一个新的主体内容实例
    pub fn new(cfg: &Arc<Mutex<Configs>>) -> Self {
        Self {
            cfg: cfg.clone(),

        }
        
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // 处理不同的消息类型
            _ => Task::none(),
        }
    }

    /// 渲染主体内容
    pub fn view(&self) -> Element<Message> {
        // 默认情况下显示一个简单的占位符
        container(
            text("Body Content Area")
                .size(24)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Shrink)
        .center_y(Length::Shrink)
        .into()
    }
}