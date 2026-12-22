//! Device descriptors only; bus enumeration and hardware drivers are future work.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceClass {
    Display,
    Input,
    Storage,
    Network,
    Audio,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceDescriptor {
    pub id: DeviceId,
    pub class: DeviceClass,
    pub vendor_id: u16,
    pub device_id: u16,
}
