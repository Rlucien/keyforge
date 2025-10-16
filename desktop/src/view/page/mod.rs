use iced::{Element, widget::{text, container}};



/**************************************************************************************************
 * PageContent Struct
 * Parameter:
 *    - page: Page - 当前页面
 * Return:
 *    - NA: NA
 * Description: 页面内容结构体
**************************************************************************************************/
pub struct PageContent {
    page: Page,
}

impl PageContent {
    pub fn new(page: Page) -> Self {
        Self {
            page,
        }
    }
}

// 定义页面消息类型
#[derive(Debug, Clone)]
pub enum PageMessage {
    Home,
    KeyManage,
    Certificate,
    Symmetric,
    Asymmetric,
    Digest,
    Settings,
}

/**************************************************************************************************
 * Page Enum
 * Parameter:
 *    - NA: NA
 * Return:
 *    - NA: NA
 * Description: 应用程序支持的页面类型
**************************************************************************************************/
#[derive(Clone, Debug, Default)]
pub enum Page {
    #[default]
    Home,

    KeyManage,
    Certificate,
    Symmetric,
    Asymmetric,
    Digest,
    Settings,

}
// 为Page实现Message关联类型
// impl Page {

// }

// // 实现PageContent的视图方法
// impl PageContent {
//     pub fn view(&self) -> Element<PageMessage> {
//         match self.page {
//             Page::Home => container().padding(20).into(),
//             Page::KeyManage => container(text("密钥管理页面")).padding(20).into(),
//             Page::Certificate => container(text("证书管理页面")).padding(20).into(),
//             Page::Symmetric => container(text("对称加密页面")).padding(20).into(),
//             Page::Asymmetric => container(text("非对称加密页面")).padding(20).into(),
//             Page::Digest => container(text("摘要算法页面")).padding(20).into(),
//             Page::Settings => container(text("设置页面")).padding(20).into(),
//         }
//     }
// }