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


/**************************************************************************************************
 * Define Module
 **************************************************************************************************/

mod app;
mod daemon;
mod login;


/**************************************************************************************************
 * Import External Packages
 **************************************************************************************************/
use iced::{
    application, window, Size
};
use iced::{Application, Command, Element, Settings, Subscription};

/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::app::{
    App
};

use crate::daemon::{self, Daemon};
use crate::login::{self, Login};

/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
const WINDOW_LOGO_ICON: &[u8] = include_bytes!("../resources/logo/logo.png");
const WINDOW_LOGIN_TITLE: &str = "KeyForge Login";
const WINDOW_DAEMON_TITLE: &str = "KeyForge Daemon";
const WINDOW_APP_TITLE: &str = "KeyForge Desktop";

const WINDOW_INITIAL_WIDTH: f32 = 1024.0;
const WINDOW_INITIAL_HEIGHT: f32 = 768.0;
const WINDOW_MIN_WIDTH: f32 = 640.0;
const WINDOW_MIN_HEIGHT: f32 = 480.0;


/**************************************************************************************************
 * Define Structs
 **************************************************************************************************/
pub struct Wndows {
    state: State,
}


/**************************************************************************************************
 * Define Enum
 **************************************************************************************************/
enum State {
    Login(Login),
    Daemon(Daemon),
    App(App),
}


/**************************************************************************************************
 * Define Window Message Enum
 **************************************************************************************************/
#[derive(Debug)]
pub enum Message {
    Service(daemon::Message),
    Loader(login::Message),
    Run(app::Message),
    Quit,
}


/**************************************************************************************************
 * Realize the Wndows Struct
**************************************************************************************************/
impl Wndows {

    fn new(config: Config) -> (Wndows, Command<Self::Message>) {
        match config {
            Config::Loader(config_path, network) => {
                let (install, command) = Login::new(config_path, network);
                (
                    Self {
                        state: State::Login(install),
                    },
                    Command::batch(vec![
                        command.map(Message::Install),
                        Command::perform(Quit(), |_| Message::Quit),
                    ]),
                )
            }
            Config::Run(cfg) => {
                let daemon_cfg =
                    DaemonConfig::from_file(Some(cfg.revaultd_config_path.clone())).unwrap();
                let (loader, command) = Loader::new(cfg, daemon_cfg);
                (
                    Self {
                        state: State::Loader(loader),
                    },
                    Command::batch(vec![
                        command.map(Message::Load),
                        Command::perform(Quit(), |_| Message::Quit),
                    ]),
                )
            }
        }
    }


    fn title(&self) -> String {
        match self.state {
            State::Login(..) => String::from(WINDOW_LOGIN_TITLE),
            State::Daemon(..) => String::from(WINDOW_DAEMON_TITLE),
            State::App(..) => String::from(WINDOW_APP_TITLE),
        }
    }


    fn update(&mut self, message: Self::Message) -> Command<Self::Message> 
    {
        if matches!(message, Message::CtrlC) {
            match &mut self.state {
                State::Installer(v) => v.stop(),
                State::Daemon(v) => v.stop(),
                State::App(v) => v.stop(),
            };
            return Command::none();
        }
    
        match message {
            Message::Service(msg) => match &mut self.state {
                State::Daemon(daemon) => daemon.update(msg),
                _ => Command::none(),
            },
            Message::Loader(msg) => match &mut self.state {
                State::Login(login) => login.update(msg),
                _ => Command::none(),
            },
            Message::Run(msg) => match &mut self.state {
                State::App(app) => app.update(msg),
                _ => Command::none(),
            },
            Message::Quit => Command::none(),
        }
    }

    fn view(&self) -> Element<Self::Message> {
        match &self.state {
            State::Login(login) => login.view(),
            State::Daemon(daemon) => daemon.view(),
            State::App(app) => app.view(),
        }
    }


    fn exit(&self) -> bool {
        match &self.state {
            State::Login(v) => v.exit(),
            State::Daemon(v) => v.exit(),
            State::App(v) => v.exit(),
        }
    }
}


/**************************************************************************************************
 * Function: main
 * Parameter:
 *    - NA: NA
 * Return:
 *    - Result: 返回应用程序的运行状态
 * Description: 程序的主函数，初始化应用程序并设置窗口属性
**************************************************************************************************/
fn main() -> iced::Result {
    application(Wndows::title, Wndows::update, Wndows::view)
        .window(window::Settings {
            size: Size::new(WINDOW_INITIAL_WIDTH, WINDOW_INITIAL_HEIGHT),
            min_size: Some(Size::new(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)),
            resizable: true,
            visible: true,
            icon: window::icon::from_file_data(WINDOW_LOGO_ICON, None).ok(),
            ..window::Settings::default()
        })
        .theme(Wndows::theme)
        .centered()
        // .run_with(App::new())
        // .map_err(|e| e.into());
        .run()
}

