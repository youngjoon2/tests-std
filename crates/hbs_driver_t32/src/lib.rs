//! TRACE32 Remote API status as reported by T32_GetState. Bootstall is a
//! distinct vendor observation, not a confirmed halted target. The status of the call is
//! checked before this integer is read (`hbs_transport::t32::RemoteApi::state`, contract 40).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebuggerState {
    Down,
    Bootstall,
    Halted,
    Running,
    Other(i32),
}
impl From<i32> for DebuggerState {
    fn from(reported: i32) -> Self {
        match reported {
            0 => DebuggerState::Down,
            1 => DebuggerState::Bootstall,
            2 => DebuggerState::Halted,
            3 => DebuggerState::Running,
            other => DebuggerState::Other(other),
        }
    }
}
