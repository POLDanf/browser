#[cxx::bridge]
mod ffi {
    struct BrowserConfig {
        home_page: String,
    }

    unsafe extern "C++" {
        include!("my-browser/ui/ui_bridge.hpp");
        fn launch_browser_ui(config: BrowserConfig);
    }

    extern "Rust" {
        fn fetch_html_page(url: &str) -> String;
    }
}