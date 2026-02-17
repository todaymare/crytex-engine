pub struct WindowOptions<'a> {
    pub resize: ResizeMode,
    pub canvas_size: (usize, usize),
    pub window_size: WindowSize,
    pub window_decoration: WindowDecoration<'a>,
}

pub enum WindowDecoration<'a> {
    Decoration {
        window_title: &'a str,
        window_icon: WindowIcon<'a>,
    },
    Undecorated,
}

pub enum ResizeMode {
    Stretch,
    KeepRatio,
    None,
    Off,
}

pub enum WindowSize {
    FullScreen,
    MaximizeWindowSize,
    SetSize(usize, usize),
    CanvasSize,
}

pub enum WindowIcon<'a> {
    ImageId(&'a str),
    DefaultIcon,
}
