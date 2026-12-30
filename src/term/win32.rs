use windows::Win32::{
    Foundation::HANDLE,
    System::Console::{
        CONSOLE_MODE, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT,
        ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
        GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode,
    },
};

#[derive(Default)]
pub struct RawTerminal {
    h_out: HANDLE,
    mode_out: CONSOLE_MODE,
    h_in: HANDLE,
    mode_in: CONSOLE_MODE,
}

impl RawTerminal {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let mut raw_term = RawTerminal::default();
        raw_term.enable_ansi()?;
        raw_term.enable_raw_mode()?;

        Ok(raw_term)
    }

    fn enable_ansi(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut mode_out = CONSOLE_MODE::default();
        unsafe {
            let h_out = GetStdHandle(STD_OUTPUT_HANDLE)?;
            GetConsoleMode(h_out, &mut mode_out)?;

            self.h_out = h_out;
            self.mode_out = mode_out;

            mode_out |= ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
            SetConsoleMode(h_out, mode_out)?;
        };

        Ok(())
    }

    fn enable_raw_mode(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut mode_in = CONSOLE_MODE::default();
        unsafe {
            let h_in = GetStdHandle(STD_INPUT_HANDLE)?;
            GetConsoleMode(h_in, &mut mode_in)?;

            self.h_in = h_in;
            self.mode_in = mode_in;

            mode_in &= !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT);
            mode_in |= ENABLE_VIRTUAL_TERMINAL_INPUT;

            SetConsoleMode(h_in, mode_in)?;
        };

        Ok(())
    }
}

impl Drop for RawTerminal {
    fn drop(&mut self) {
        if let Err(e) = unsafe { SetConsoleMode(self.h_out, self.mode_out) } {
            log::error!("could not restore the console mode for output: {e}");
        }

        if let Err(e) = unsafe { SetConsoleMode(self.h_in, self.mode_in) } {
            log::error!("could not restore the console mode for input: {e}");
        }
    }
}
