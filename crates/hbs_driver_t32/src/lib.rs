//! TRACE32 Remote API status as reported by T32_GetState. Bootstall is a
//! distinct vendor observation, not a confirmed halted target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebuggerState {
    Down,
    Bootstall,
    Halted,
    Running,
    Other(i32),
}
pub fn state_result(status: i32, reported: i32) -> Result<DebuggerState, i32> {
    if status != 0 {
        return Err(status);
    }
    Ok(DebuggerState::from(reported))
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
