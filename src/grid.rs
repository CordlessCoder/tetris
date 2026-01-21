use crate::Cell;

#[derive(Debug, Clone)]
pub struct Row {
    empty_count: u16,
    columns: Box<[Cell]>,
}

impl Row {
    pub fn new(width: u16) -> Self {
        let columns: Box<[Cell]> = core::iter::repeat_n(Cell { content: None }, width.into()).collect();
        Row {
            columns,
            empty_count: width,
        }
    }
}

pub struct Grid {
    width: u16,
    height: u16,
    rows: Box<[Row]>,
}

impl Grid {
    pub fn new(width: u16, height: u16) -> Self {
        Grid {
            width,
            height,
            rows: core::iter::repeat_with(|| Row::new(width)).collect(),
        }
    }
    // fn display(&self, mut writer: impl Write, ansi_color: bool) -> std::io::Result<()> {
    //     queue!(writer, MoveTo(0, 0)).unwrap();
    //     for line in self.lines() {
    //         for cell in line {
    //             let color = cell.cell.get_color();
    //             if ansi_color {
    //                 let mut style = ContentStyle::new();
    //                 style.foreground_color = Some(color);
    //                 queue!(writer, PrintStyledContent(StyledContent::new(style, cell)))?;
    //             } else {
    //                 queue!(writer, Print(cell))?;
    //             }
    //         }
    //         queue!(writer, MoveToNextLine(1))?;
    //     }
    //     Ok(())
    // }
}
