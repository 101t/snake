fn main() {
    // Gives nomsi.exe its icon in Explorer and the taskbar.
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .compile()
        .expect("could not add the icon to the program");
}
