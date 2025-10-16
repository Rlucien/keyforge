/**************************************************************************************************
 * @file main.rs
 * @authors Lucien
 * @brief
 * @n the main function invoking the application structure and logic.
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
#![windows_subsystem = "windows"]


mod app;
mod view;
mod style;
mod utils;


/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use iced;
use std::{
    borrow::Cow,
    sync::{Arc, Mutex}
};
use env_logger::{Builder, Target};
use std::fs::{OpenOptions};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
// use shared::{KeyRequest, KeyResponse, encrypt_message, decrypt_message};
use crate::app::App;
use crate::style::types::font::{
    FONT_FAMILY_NAME,
    FONT_SIZE_BODY,
    LXGWWENKAI_BYTES,
    LXGWWENKAI_BOLD_BYTES,
    LXGWWENKAI_LIGHT_BYTES,
    FONT_ICON_BYTES,
};
use crate::utils::{
    CONFIGS,
    APP_NAME_LOWERCASE,
    configuration::{
        Configuration, ToSize, ToPosition,
        WINDOW_ICON
    }
};



/**************************************************************************************************
 * Function: main
 * Parameter:
 *    - NA: NA
 * Return:
 *    - Result: 返回应用程序的运行状态
 * Description: 程序的主函数，初始化应用程序并设置窗口属性
**************************************************************************************************/
#[tokio::main]
async fn main() -> iced::Result {

    let configs = CONFIGS.clone();
    let cfg= Arc::new(Mutex::new(configs));

    // 预构建窗口设置
    let window_settings = {
        let Configuration {size,position,min_size, .. 
        } = cfg.lock().unwrap().window;

        iced::window::Settings {
            size: size.to_size(),
            position: position.to_position(),
            min_size: Some(min_size.to_size()),
            max_size: None,
            visible: true,
            resizable: true,
            decorations: false,            //隐藏窗口装饰（标题栏、边框等）
            transparent: false,            // 透明窗口
            icon: iced::window::icon::from_rgba(WINDOW_ICON.to_vec(), 32, 32).ok(),
            ..Default::default()
        }
    };

    // 预构建应用设置
    let app_settings = iced::Settings {
        // id 为 Linux Wayland 所需
        id: Some(String::from(APP_NAME_LOWERCASE)),
        fonts: vec![
            Cow::Borrowed(LXGWWENKAI_BYTES),
            Cow::Borrowed(LXGWWENKAI_BOLD_BYTES),
            Cow::Borrowed(LXGWWENKAI_LIGHT_BYTES),
            Cow::Borrowed(FONT_ICON_BYTES),
        ],
        default_font: iced::Font::with_name(FONT_FAMILY_NAME),
        default_text_size: iced::Pixels(FONT_SIZE_BODY),
        antialiasing: true,
        ..Default::default()
    };

    // 启动应用
    iced::application(App::title, App::update, App::view)
        .settings(app_settings)
        .window(window_settings)
        .subscription(App::subscription)
        .theme(App::theme)
        .scale_factor(App::scale_factor)
        .run_with(|| App::new(&cfg))

}
