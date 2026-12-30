use windows::Win32::System::Console::{
    CONSOLE_MODE, ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode,
    GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleMode,
};

pub fn enable_ansi() -> Result<(), Box<dyn std::error::Error>> {
    let mut mode = CONSOLE_MODE::default();
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE)?;
        GetConsoleMode(h, &mut mode)?;
        mode |= ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        SetConsoleMode(h, mode)?;
    };

    Ok(())
}
