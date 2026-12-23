//! Bounded service registry and lifecycle state machine.
//!
//! This is kernel-side metadata only. It does not execute service code,
//! schedule processes, or provide IPC; those require the future userspace ABI.

pub const MAX_SERVICE_NAME: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct ServiceId(pub u16);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupMode {
    Boot,
    OnDemand,
    Manual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceState {
    Stopped,
    Starting,
    Running,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServiceCapabilities(pub u32);

impl ServiceCapabilities {
    pub const NONE: Self = Self(0);
    pub const DISPLAY: Self = Self(1 << 0);
    pub const INPUT: Self = Self(1 << 1);
    pub const STORAGE: Self = Self(1 << 2);
    pub const NETWORK: Self = Self(1 << 3);
    pub const AUDIO: Self = Self(1 << 4);

    pub const fn contains(self, requested: Self) -> bool {
        self.0 & requested.0 == requested.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServiceSpec {
    pub id: ServiceId,
    pub name: &'static str,
    pub startup: StartupMode,
    pub capabilities: ServiceCapabilities,
    pub dependency: Option<ServiceId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServiceRecord {
    pub spec: ServiceSpec,
    pub state: ServiceState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceError {
    Full,
    InvalidName,
    DuplicateId,
    DuplicateName,
    UnknownService,
    DependencyNotRunning,
    DependencyInUse,
    InvalidTransition,
}

pub struct ServiceManager<const N: usize> {
    records: [Option<ServiceRecord>; N],
    len: usize,
}

impl<const N: usize> ServiceManager<N> {
    pub const fn new() -> Self {
        Self {
            records: [None; N],
            len: 0,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn register(&mut self, spec: ServiceSpec) -> Result<(), ServiceError> {
        let name_len = spec.name.len();
        if name_len == 0 || name_len > MAX_SERVICE_NAME {
            return Err(ServiceError::InvalidName);
        }
        if self.records.iter().flatten().any(|r| r.spec.id == spec.id) {
            return Err(ServiceError::DuplicateId);
        }
        if self.records.iter().flatten().any(|r| r.spec.name == spec.name) {
            return Err(ServiceError::DuplicateName);
        }
        if self.len == N {
            return Err(ServiceError::Full);
        }
        self.records[self.len] = Some(ServiceRecord {
            spec,
            state: ServiceState::Stopped,
        });
        self.len += 1;
        Ok(())
    }

    pub fn get(&self, id: ServiceId) -> Option<ServiceRecord> {
        self.records.iter().flatten().find(|r| r.spec.id == id).copied()
    }

    /// Request startup. A declared dependency must already be running.
    pub fn request_start(&mut self, id: ServiceId) -> Result<(), ServiceError> {
        let index = self.index_of(id).ok_or(ServiceError::UnknownService)?;
        let record = self.records[index].ok_or(ServiceError::UnknownService)?;
        if record.state != ServiceState::Stopped && record.state != ServiceState::Failed {
            return Err(ServiceError::InvalidTransition);
        }
        if let Some(dependency) = record.spec.dependency {
            let dependency = self.get(dependency).ok_or(ServiceError::UnknownService)?;
            if dependency.state != ServiceState::Running {
                return Err(ServiceError::DependencyNotRunning);
            }
        }
        self.records[index] = Some(ServiceRecord {
            state: ServiceState::Starting,
            ..record
        });
        Ok(())
    }

    pub fn mark_running(&mut self, id: ServiceId) -> Result<(), ServiceError> {
        self.transition(id, ServiceState::Starting, ServiceState::Running)
    }

    pub fn mark_failed(&mut self, id: ServiceId) -> Result<(), ServiceError> {
        let index = self.index_of(id).ok_or(ServiceError::UnknownService)?;
        let record = self.records[index].ok_or(ServiceError::UnknownService)?;
        if record.state != ServiceState::Starting && record.state != ServiceState::Running {
            return Err(ServiceError::InvalidTransition);
        }
        self.records[index] = Some(ServiceRecord {
            state: ServiceState::Failed,
            ..record
        });
        Ok(())
    }

    /// Stop a service only when no active service declares it as a dependency.
    pub fn request_stop(&mut self, id: ServiceId) -> Result<(), ServiceError> {
        let index = self.index_of(id).ok_or(ServiceError::UnknownService)?;
        let record = self.records[index].ok_or(ServiceError::UnknownService)?;
        if record.state != ServiceState::Running && record.state != ServiceState::Failed {
            return Err(ServiceError::InvalidTransition);
        }
        if self.records.iter().flatten().any(|other| {
            other.spec.dependency == Some(id)
                && (other.state == ServiceState::Starting || other.state == ServiceState::Running)
        }) {
            return Err(ServiceError::DependencyInUse);
        }
        self.records[index] = Some(ServiceRecord {
            state: ServiceState::Stopped,
            ..record
        });
        Ok(())
    }

    fn transition(
        &mut self,
        id: ServiceId,
        expected: ServiceState,
        next: ServiceState,
    ) -> Result<(), ServiceError> {
        let index = self.index_of(id).ok_or(ServiceError::UnknownService)?;
        let record = self.records[index].ok_or(ServiceError::UnknownService)?;
        if record.state != expected {
            return Err(ServiceError::InvalidTransition);
        }
        self.records[index] = Some(ServiceRecord { state: next, ..record });
        Ok(())
    }

    fn index_of(&self, id: ServiceId) -> Option<usize> {
        self.records[..self.len]
            .iter()
            .position(|record| record.is_some_and(|r| r.spec.id == id))
    }
}

impl<const N: usize> Default for ServiceManager<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE: ServiceId = ServiceId(1);
    const DISPLAY: ServiceId = ServiceId(2);

    fn spec(id: ServiceId, name: &'static str, dependency: Option<ServiceId>) -> ServiceSpec {
        ServiceSpec {
            id,
            name,
            startup: StartupMode::Boot,
            capabilities: ServiceCapabilities::NONE,
            dependency,
        }
    }

    #[test]
    fn services_start_only_after_dependencies() {
        let mut manager = ServiceManager::<4>::new();
        manager.register(spec(CORE, "core", None)).unwrap();
        manager.register(spec(DISPLAY, "display", Some(CORE))).unwrap();

        assert_eq!(manager.request_start(DISPLAY), Err(ServiceError::DependencyNotRunning));
        manager.request_start(CORE).unwrap();
        manager.mark_running(CORE).unwrap();
        manager.request_start(DISPLAY).unwrap();
        manager.mark_running(DISPLAY).unwrap();
        assert_eq!(manager.get(DISPLAY).unwrap().state, ServiceState::Running);
    }

    #[test]
    fn active_dependents_prevent_dependency_stop() {
        let mut manager = ServiceManager::<4>::new();
        manager.register(spec(CORE, "core", None)).unwrap();
        manager.register(spec(DISPLAY, "display", Some(CORE))).unwrap();
        manager.request_start(CORE).unwrap();
        manager.mark_running(CORE).unwrap();
        manager.request_start(DISPLAY).unwrap();
        manager.mark_running(DISPLAY).unwrap();

        assert_eq!(manager.request_stop(CORE), Err(ServiceError::DependencyInUse));
        manager.request_stop(DISPLAY).unwrap();
        manager.request_stop(CORE).unwrap();
    }

    #[test]
    fn duplicate_ids_and_names_are_rejected() {
        let mut manager = ServiceManager::<2>::new();
        manager.register(spec(CORE, "core", None)).unwrap();
        assert_eq!(manager.register(spec(CORE, "other", None)), Err(ServiceError::DuplicateId));
        assert_eq!(manager.register(spec(ServiceId(3), "core", None)), Err(ServiceError::DuplicateName));
    }

    #[test]
    fn capacity_and_invalid_transitions_are_bounded() {
        let mut manager = ServiceManager::<1>::new();
        manager.register(spec(CORE, "core", None)).unwrap();
        assert_eq!(manager.register(spec(DISPLAY, "display", None)), Err(ServiceError::Full));
        assert_eq!(manager.mark_running(CORE), Err(ServiceError::InvalidTransition));
        assert_eq!(manager.request_stop(CORE), Err(ServiceError::InvalidTransition));
    }
}
