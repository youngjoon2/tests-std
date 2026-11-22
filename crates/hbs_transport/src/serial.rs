//! Pure DCB values. Numeric values follow Microsoft's DCB reference; hardware acceptance
//! is a later SetCommState result, never inferred from this table.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    None,
    Odd,
    Even,
    Mark,
    Space,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopBits {
    One,
    OneAndHalf,
    Two,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowControl {
    None,
    /// Outbound CTS gating only. RTS remains at the explicitly requested level.
    Cts,
    XonXoff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SerialSettings {
    pub baud: u32,
    pub data_bits: u8,
    pub parity: Parity,
    pub stop_bits: StopBits,
    pub flow: FlowControl,
    pub dtr: bool,
    pub rts: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsProblem {
    Baud { value: u32 },
    DataBits { value: u8 },
    StopCombination { data_bits: u8, stop_bits: StopBits },
    TransportMismatch,
}

/// An explicit DCB projection, independent of Windows handles and usable in pure tests.
/// Reserved fields and unused characters are zero when N5a builds the actual DCB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DcbSettings {
    pub baud_rate: u32,
    pub byte_size: u8,
    pub parity: u8,
    pub stop_bits: u8,
    pub binary: bool,
    pub parity_check: bool,
    pub cts_flow: bool,
    pub dsr_flow: bool,
    pub dtr_control: u32,
    pub dsr_sensitivity: bool,
    pub tx_continue_on_xoff: bool,
    pub output_xon: bool,
    pub input_xon: bool,
    pub replace_error: bool,
    pub discard_null: bool,
    pub rts_control: u32,
    pub abort_on_error: bool,
    pub xon_limit: u16,
    pub xoff_limit: u16,
    pub xon_char: u8,
    pub xoff_char: u8,
}

impl SerialSettings {
    pub fn to_dcb(self) -> Result<DcbSettings, SettingsProblem> {
        if !matches!(
            self.baud,
            110 | 300
                | 600
                | 1200
                | 2400
                | 4800
                | 9600
                | 14400
                | 19200
                | 38400
                | 57600
                | 115200
                | 128000
                | 256000
        ) {
            return Err(SettingsProblem::Baud { value: self.baud });
        }
        if !(5..=8).contains(&self.data_bits) {
            return Err(SettingsProblem::DataBits {
                value: self.data_bits,
            });
        }
        if (self.data_bits == 5 && self.stop_bits == StopBits::Two)
            || (self.data_bits != 5 && self.stop_bits == StopBits::OneAndHalf)
        {
            return Err(SettingsProblem::StopCombination {
                data_bits: self.data_bits,
                stop_bits: self.stop_bits,
            });
        }
        Ok(DcbSettings {
            baud_rate: self.baud,
            byte_size: self.data_bits,
            parity: match self.parity {
                Parity::None => 0,
                Parity::Odd => 1,
                Parity::Even => 2,
                Parity::Mark => 3,
                Parity::Space => 4,
            },
            stop_bits: match self.stop_bits {
                StopBits::One => 0,
                StopBits::OneAndHalf => 1,
                StopBits::Two => 2,
            },
            binary: true,
            parity_check: self.parity != Parity::None,
            cts_flow: self.flow == FlowControl::Cts,
            dsr_flow: false,
            dtr_control: u32::from(self.dtr),
            dsr_sensitivity: false,
            tx_continue_on_xoff: false,
            output_xon: self.flow == FlowControl::XonXoff,
            input_xon: self.flow == FlowControl::XonXoff,
            replace_error: false,
            discard_null: false,
            rts_control: u32::from(self.rts),
            abort_on_error: true,
            xon_limit: 128,
            xoff_limit: 128,
            xon_char: 0x11,
            xoff_char: 0x13,
        })
    }
}
