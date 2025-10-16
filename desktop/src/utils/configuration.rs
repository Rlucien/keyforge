/**************************************************************************************************
 * @file config/windows.rs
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


pub const WINDOW_ICON: &[u8] = include_bytes!("../../assets/icons/logo.png");

/**************************************************************************************************
 * Import External Packages
**************************************************************************************************/
use iced::{Size, Point, window::Position};
use serde::{Serialize, Deserialize};
use log::{debug, warn, error};


/**************************************************************************************************
 * Import Internal Packages
**************************************************************************************************/
use crate::view::sidebar::SideMode;
use crate::style::types::lang::Language;
use crate::utils::APP_NAME_LOWERCASE;


/**************************************************************************************************
 * ConfigWindow 结构体
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug)]
pub struct Configuration {
    pub position: PositionTuple,
    pub size: SizeTuple,
    pub min_size: SizeTuple,
    pub scale_factor: f64,
    pub sidemode: SideMode,
    pub side_width: f32,
    pub header_height: f32,
    pub footer_height: f32,

    pub language: Language,
}


/**************************************************************************************************
 * ConfigWindow 方法
**************************************************************************************************/
impl Configuration {

    /**********************************************************************************************
     * 常量定义
    **********************************************************************************************/
    pub const WINDOW_INITIAL_POS_X: f32 = 0.0;
    pub const WINDOW_INITIAL_POS_Y: f32 = 0.0;
    pub const WINDOW_INITIAL_WIDTH: f32 = 1200.0;
    pub const WINDOW_INITIAL_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 800.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 600.0;

    pub const SIDE_COMPACT_INITIAL_WIDTH: f32 = 60.0;
    pub const SIDE_FULL_INITIAL_WIDTH: f32 = 200.0;
    pub const HEADER_INITIAL_HEIGHT: f32 = 40.0;
    pub const FOOTER_INITIAL_HEIGHT: f32 = 40.0;

    const WINDOW_FILE_NAME: &str = "window_config";
    // const APP_NANE_LOWERCASE: &str = "ecipher";


    /**********************************************************************************************
     * path: 获取配置文件路径
    **********************************************************************************************/
    pub fn path() -> String {
        format!("{}/{}.toml", env!("CARGO_MANIFEST_DIR"), Self::WINDOW_FILE_NAME)
    }


    /**********************************************************************************************
     * load: 加载配置文件
    **********************************************************************************************/
    pub fn load() -> Self {
        confy::load::<Configuration>(
            APP_NAME_LOWERCASE, 
            Self::WINDOW_FILE_NAME
        )
        .unwrap_or_else(|err| {
            eprintln!("Failed to load window config: {}", err);
            // Try to save default config
            if let Err(store_err) = confy::store(
                APP_NAME_LOWERCASE, 
                Self::WINDOW_FILE_NAME, 
                Configuration::default()
            ) {
                eprintln!("Failed to store default window config: {}", store_err);
            }
            Configuration::default()
        })
    }

    
    /**********************************************************************************************
     * store: 保存配置文件
    **********************************************************************************************/
    pub fn store(self) {
        if let Err(err) = confy::store(
            APP_NAME_LOWERCASE, 
            Self::WINDOW_FILE_NAME, self
        ) {
            eprintln!("Failed to store window config: {}", err);
        }
    }
}


/**************************************************************************************************
 * Configuration 默认实现
**************************************************************************************************/
impl Default for Configuration {
    fn default() -> Self {
        Self {
            position: PositionTuple(
                Self::WINDOW_INITIAL_POS_X, 
                Self::WINDOW_INITIAL_POS_Y
            ),
            size: SizeTuple(
                Self::WINDOW_INITIAL_WIDTH, 
                Self::WINDOW_INITIAL_HEIGHT
            ),
            min_size: SizeTuple(
                Self::WINDOW_MIN_WIDTH, 
                Self::WINDOW_MIN_HEIGHT
            ),
            scale_factor: 1.0,
            sidemode: SideMode::Full,
            side_width: Self::SIDE_FULL_INITIAL_WIDTH,
            header_height: Self::HEADER_INITIAL_HEIGHT,
            footer_height: Self::FOOTER_INITIAL_HEIGHT,
            
            language: Language::English,
        }
    }
}


/**************************************************************************************************
 * PositionTuple 和 SizeTuple 结构体
**************************************************************************************************/
#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug)]
pub struct PositionTuple(pub f32, pub f32);

#[derive(Serialize, Deserialize, Copy, Clone, PartialEq, Debug)]
pub struct SizeTuple(pub f32, pub f32);


/**************************************************************************************************
 * PositionTuple 转换为 Position 的 Trait
**************************************************************************************************/
pub trait ToPosition {
    fn to_position(self) -> Position;
}


/**************************************************************************************************
 * PositionTuple 转换为 Position 的方法
**************************************************************************************************/
impl ToPosition for PositionTuple {
    fn to_position(self) -> Position {
        Position::Specific(Point {
            x: self.0,
            y: self.1,
        })
    }
}


/**************************************************************************************************
 * PositionTuple 转换为 Point 的 Trait
**************************************************************************************************/
#[allow(dead_code)]
pub trait ToPoint {
    fn to_point(self) -> Point;
}


/**************************************************************************************************
 * PositionTuple 转换为 Point 的方法
**************************************************************************************************/
impl ToPoint for PositionTuple {
    fn to_point(self) -> Point {
        Point {
            x: self.0,
            y: self.1,
        }
    }
}


/**************************************************************************************************
 * SizeTuple 转换为 Size 的 Trait
**************************************************************************************************/
pub trait ToSize {
    fn to_size(self) -> Size;
}


/**************************************************************************************************
 * SizeTuple 转换为 Size 的方法
**************************************************************************************************/
impl ToSize for SizeTuple {
    fn to_size(self) -> Size {
        Size {
            width: self.0,
            height: self.1,
        }
    }
}