//! Original, allocation-free process lifecycle primitives.
//!
//! This module describes legal lifecycle transitions only. It does not yet
//! create address spaces, load executable images, schedule tasks, or enter
//! user mode.

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct ProcessId(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct AddressSpaceId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessState {
    Created,
    Ready,
    Running,
    Blocked,
    Exited,
}

/// A rejected process lifecycle transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidProcessTransition {
    pub from: ProcessState,
    pub to: ProcessState,
}

impl ProcessState {
    /// Returns whether the requested lifecycle transition is legal.
    ///
    /// Legal transitions:
    /// Created -> Ready | Exited
    /// Ready -> Running | Exited
    /// Running -> Ready | Blocked | Exited
    /// Blocked -> Ready | Exited
    /// Exited -> (none)
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Created, Self::Ready)
                | (Self::Created, Self::Exited)
                | (Self::Ready, Self::Running)
                | (Self::Ready, Self::Exited)
                | (Self::Running, Self::Ready)
                | (Self::Running, Self::Blocked)
                | (Self::Running, Self::Exited)
                | (Self::Blocked, Self::Ready)
                | (Self::Blocked, Self::Exited)
        )
    }

    /// Validates and returns the next state without mutating any process data.
    pub const fn transition(
        self,
        next: Self,
    ) -> Result<Self, InvalidProcessTransition> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(InvalidProcessTransition { from: self, to: next })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{InvalidProcessTransition, ProcessState};

    #[test]
    fn accepts_normal_process_lifecycle() {
        assert_eq!(
            ProcessState::Created.transition(ProcessState::Ready),
            Ok(ProcessState::Ready)
        );
        assert_eq!(
            ProcessState::Ready.transition(ProcessState::Running),
            Ok(ProcessState::Running)
        );
        assert_eq!(
            ProcessState::Running.transition(ProcessState::Blocked),
            Ok(ProcessState::Blocked)
        );
        assert_eq!(
            ProcessState::Blocked.transition(ProcessState::Ready),
            Ok(ProcessState::Ready)
        );
        assert_eq!(
            ProcessState::Running.transition(ProcessState::Exited),
            Ok(ProcessState::Exited)
        );
    }

    #[test]
    fn rejects_running_a_process_before_it_is_ready() {
        assert_eq!(
            ProcessState::Created.transition(ProcessState::Running),
            Err(InvalidProcessTransition {
                from: ProcessState::Created,
                to: ProcessState::Running,
            })
        );
    }

    #[test]
    fn exited_process_is_terminal() {
        for next in [
            ProcessState::Created,
            ProcessState::Ready,
            ProcessState::Running,
            ProcessState::Blocked,
            ProcessState::Exited,
        ] {
            assert!(!ProcessState::Exited.can_transition_to(next));
        }
    }

    #[test]
    fn every_state_rejects_self_transition() {
        for state in [
            ProcessState::Created,
            ProcessState::Ready,
            ProcessState::Running,
            ProcessState::Blocked,
            ProcessState::Exited,
        ] {
            assert!(!state.can_transition_to(state));
        }
    }
}
