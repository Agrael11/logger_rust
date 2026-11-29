use chrono;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{OnceLock, Mutex};

pub use logger_macros::log_scope;

#[repr(i32)]
pub enum Color {Black = 0, Red = 1, Green = 2, Yellow = 3, Blue = 4, Magenta = 5, Cyan = 6, White = 7, Reset = -1}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {Debug , Info, Warning, Error, Fatal}
impl Level {
    pub fn name(&self) -> &'static str {
        match self {
            Level::Debug => "Debug",
            Level::Info => "Info",
            Level::Warning => "Warning",
            Level::Error => "Error",
            Level::Fatal => "Fatal",
        }
    }

    pub fn color(&self) -> (Color, bool, bool) {
        match self {
            Level::Debug => (Color::White, false, true),
            Level::Info => (Color::Blue, false, true),
            Level::Warning => (Color::Yellow, false, true),
            Level::Error => (Color::Red, false, true),
            Level::Fatal => (Color::Red, false, false),
        }
    }
}



pub struct LogScope;
impl LogScope {
    pub fn new(file: &str, function: &str) -> Self {
        log_enter_scope(file.to_string(), function.to_string());
        Self
    }
}

impl Drop for LogScope {
    fn drop(&mut self) {
        log_exit_scope();
    }
}

pub static LOGGER: OnceLock<Mutex<Logger>> = OnceLock::new();

pub fn log_global(level: Level, message: String) {
    if LOGGER.get().is_none() { return; }
    LOGGER.get().unwrap().lock().unwrap().log(level, &message);
}

pub fn log_custom_header_global(level: Level, header: String, message: String) {
    if LOGGER.get().is_none() { return; }
    LOGGER.get().unwrap().lock().unwrap().log_custom_header(level, &message, &header);
}

#[macro_export]
macro_rules! log {
    ($level:expr, $($arg:tt)*) => {
        $crate::log_global($level, format!($($arg)*));
    };
}

#[macro_export]
macro_rules! log_with_custom_header {
    ($header:expr, $level:expr, $($arg:tt)*) => {
        $crate::log_custom_header_global($level, $header, format!($($arg)*));
    };
}

pub fn log_init(logger: Logger) {
    if LOGGER.set(Mutex::new(logger)).is_err() {
        log_custom_header_global(Level::Error, "logger.rs/log_init".to_string(),  "Logger already initialized".to_string());
    }
}

pub fn log_enter_scope(module: String, submodule: String) {
    if LOGGER.get().is_none() { return; }
    let mut logger = LOGGER.get().unwrap().lock().unwrap();
    logger.enter_module(module);
    logger.enter_submodule(submodule);
}

pub fn log_exit_scope()
{
    if LOGGER.get().is_none() { return; }
    let mut logger = LOGGER.get().unwrap().lock().unwrap();
    logger.exit_submodule();
    logger.exit_module();
}




fn format_current_time_date(format: &str) -> String {
    let local_now = chrono::offset::Local::now();
    local_now.format(format).to_string()
}

fn make_color(color: Color, background: bool, bright: bool) -> String {
    if matches!(color, Color::Reset)
    {
        return "\x1b[0m".to_string();
    }

    let mut col: i32 = color as i32;

    if background
    {
        col += 40;
    }
    else
    {
        col += 30;
    }

    if bright
    {
        col += 60;
    }

    format!("\x1b[{col}m")
}



pub struct Logger {
    file_name: String,
    module_name: String,
    submodule_name: String,
    timed_copy_name: String,
    module_stack: Vec<String>,
    header_stack: Vec<String>,
    print_to_file: bool,
    override_file: bool,
    opened_file: bool,
    save_timed_copy: bool,
    linebreak: bool,
    minimum_print_level: Level,
    minimum_file_level: Level
}

impl Logger {
    pub fn new(minimum_print_level: Level, minimum_file_level: Level, print_to_file: bool, log_file_name : &str, save_timed_copy: bool, override_file: bool, base_module_name: &str) -> Self { Self {
        file_name: log_file_name.to_string(),
        module_name: base_module_name.to_string(),
        submodule_name: "".to_string(),
        timed_copy_name: "".to_string(),
        module_stack: Vec::new(),
        header_stack: Vec::new(),
        print_to_file,
        override_file,
        opened_file: false,
        save_timed_copy,
        linebreak: true,
        minimum_print_level,
        minimum_file_level
    } }

    pub fn next_no_linebreak(&mut self) {
        self.linebreak = false;
    }

    pub fn enter_module(&mut self, module_name: String) {
        self.module_stack.push(self.module_name.clone());
        self.module_name = module_name;
    }

    pub fn exit_module(&mut self) {
        self.module_name = self.module_stack.pop().unwrap_or_default();
    }

    pub fn enter_submodule(&mut self, submodule_name: String) {
        self.header_stack.push(self.submodule_name.clone());
        self.submodule_name = submodule_name;
    }

    pub fn exit_submodule(&mut self) {
        self.submodule_name = self.header_stack.pop().unwrap_or_default();
    }

    pub fn log(&mut self, level: Level, message: &str)
    {
        let header: String;
        if !self.module_name.is_empty() && !self.submodule_name.is_empty()
        {
            header = format!("{}/{}", self.module_name, self.submodule_name);
        }
        else if !self.module_name.is_empty()
        {
            header = format!("{}", self.module_name);
        }
        else
        {
            header = "".to_string();
        }

        self.log_custom_header(level, message, &header)
    }

    pub fn log_custom_header(&mut self, level: Level, message: &str, header: &str)
    {
        let real_time = format_current_time_date("%Y-%m-%d %X");

        if level >= self.minimum_print_level {
            self.log_console(&level, message, &real_time, header);
        }

        if self.print_to_file && level >= self.minimum_file_level && !self.file_name.is_empty() {
            self.log_file(&level, message, &real_time, header);
        }
    }

    fn log_console(&mut self, level: &Level, message: &str, time: &str, header: &str) {
        let gray = make_color(Color::White, false, false);
        let blue = make_color(Color::Blue, false, true);
        let cyan = make_color(Color::Cyan, false, true);

        let level_string = level.name();
        let (color, bg, bright) = level.color();
        let level_color: String = make_color(color, bg, bright);

        let msg: String;

        if header.is_empty()
        {
            msg = format!("[{level_color}{level_string}{gray} @ {blue}{time}{gray}] {message}");
        }
        else {
            msg = format!("[{level_color}{level_string}{gray} @ {blue}{time}{gray}] [{cyan}{header}{gray}] {message}");
        }

        if self.linebreak {
            println!("{msg}")
        }
        else {
            print!("{msg}")
        }

        self.linebreak = true;
    }


    fn write_to_file(&mut self, file_name: &str, file_content: &str) -> bool
    {
        let append = self.opened_file || !self.override_file;

        let result = OpenOptions::new()
            .write(true)
            .append(append)
            .truncate(!append)
            .create(true)
            .open(file_name)
            .and_then(|mut file| writeln!(file, "{}", file_content));
        match result {
            Ok(_) => true,
            Err(error) => {
                let level = Level::Error;
                let error_text = format!("Error writing to file: {error}");
                let header = "Logger_Lib/write-to_file";
                let time = format_current_time_date("%Y-%m-%d %X");

                self.log_console(&level,  &error_text, &time, &header);
                false
            }
        }
    }

    fn log_file(&mut self, level: &Level, message: &str, time: &str, header: &str) {
        let file_name = self.file_name.clone();
        let level_string = level.name();
        let msg: String;

        if header.is_empty()
        {
            msg = format!("[{level_string} @ {time}] {message}");
        }
        else {
            msg = format!("[{level_string} @ {time}] [{header}] {message}");
        }

        if !self.write_to_file(&file_name, &msg)
        {
            return;
        }

        self.opened_file = true;

        if self.save_timed_copy {
            if self.timed_copy_name.is_empty()
            {
                let date = format_current_time_date("%Y-%m-%d");
                let time = format_current_time_date("%H-%M-%S");
                self.timed_copy_name = format!("{date}_{time}_{file_name}");
            }
            let timed_copy_name = self.timed_copy_name.clone();

            self.write_to_file(&timed_copy_name, &msg);
        }
    }
}