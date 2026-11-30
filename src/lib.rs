#![forbid(unsafe_code)]
//! SigmaOS LocalSend integration: local network file transfer management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LocalSendError {
    #[error("device not found: {0}")]
    DeviceNotFound(String),
    #[error("transfer failed: {0}")]
    TransferFailed(String),
    #[error("invalid file: {0}")]
    InvalidFile(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DeviceType {
    Desktop,
    Mobile,
    Laptop,
    Server,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalDevice {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub device_type: DeviceType,
}
impl LocalDevice {
    pub fn new(id: &str, name: &str, ip: &str, device_type: DeviceType) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ip: ip.into(),
            device_type,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransferStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTransfer {
    pub id: String,
    pub filename: String,
    pub size_bytes: u64,
    pub target_device: String,
    pub status: TransferStatus,
}
impl FileTransfer {
    pub fn new(
        id: &str,
        filename: &str,
        size_bytes: u64,
        target_device: &str,
    ) -> Result<Self, LocalSendError> {
        if filename.is_empty() {
            return Err(LocalSendError::InvalidFile(
                "filename cannot be empty".into(),
            ));
        }
        Ok(Self {
            id: id.into(),
            filename: filename.into(),
            size_bytes,
            target_device: target_device.into(),
            status: TransferStatus::Pending,
        })
    }
    pub fn start(&mut self) {
        self.status = TransferStatus::InProgress;
    }
    pub fn complete(&mut self) {
        self.status = TransferStatus::Completed;
    }
    pub fn fail(&mut self) {
        self.status = TransferStatus::Failed;
    }
}

pub struct LocalSendManager {
    devices: Vec<LocalDevice>,
    transfers: Vec<FileTransfer>,
}
impl LocalSendManager {
    pub fn new() -> Self {
        Self {
            devices: vec![],
            transfers: vec![],
        }
    }
    pub fn add_device(&mut self, d: LocalDevice) {
        self.devices.push(d);
    }
    pub fn start_transfer(&mut self, t: FileTransfer) -> Result<(), LocalSendError> {
        if !self.devices.iter().any(|d| d.id == t.target_device) {
            return Err(LocalSendError::DeviceNotFound(t.target_device.clone()));
        }
        self.transfers.push(t);
        Ok(())
    }
    pub fn completed_transfers(&self) -> Vec<&FileTransfer> {
        self.transfers
            .iter()
            .filter(|t| t.status == TransferStatus::Completed)
            .collect()
    }
}
impl Default for LocalSendManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_device_and_transfer_aaa() {
        // Arrange
        let mut mgr = LocalSendManager::new();
        mgr.add_device(LocalDevice::new(
            "dev-1",
            "My Phone",
            "192.168.1.50",
            DeviceType::Mobile,
        ));
        let t = FileTransfer::new("tx-1", "photo.jpg", 2_048_000, "dev-1").unwrap();
        // Act
        mgr.start_transfer(t).unwrap();
        // Assert
        assert_eq!(mgr.transfers.len(), 1);
    }
    #[test]
    fn test_complete_transfer_aaa() {
        // Arrange
        let mut t = FileTransfer::new("tx-2", "doc.pdf", 500_000, "dev-2").unwrap();
        t.start();
        // Act
        t.complete();
        // Assert
        assert_eq!(t.status, TransferStatus::Completed);
    }
    #[test]
    fn test_device_not_found_aaa() {
        // Arrange
        let mut mgr = LocalSendManager::new();
        let t = FileTransfer::new("tx-3", "file.zip", 1_000, "unknown-device").unwrap();
        // Act
        let result = mgr.start_transfer(t);
        // Assert
        assert!(matches!(result, Err(LocalSendError::DeviceNotFound(_))));
    }
    #[test]
    fn test_invalid_filename_aaa() {
        // Arrange / Act
        let result = FileTransfer::new("tx-4", "", 100, "dev");
        // Assert
        assert!(matches!(result, Err(LocalSendError::InvalidFile(_))));
    }

    #[test]
    fn test_transfer_full_lifecycle_aaa() {
        // Arrange
        let mut t = FileTransfer::new("tx", "f.bin", 100, "dev").unwrap();
        // Act & Assert
        assert_eq!(t.status, TransferStatus::Pending);
        t.start();
        assert_eq!(t.status, TransferStatus::InProgress);
        t.complete();
        assert_eq!(t.status, TransferStatus::Completed);
    }

    #[test]
    fn test_completed_transfers_filter_aaa() {
        // Arrange
        let mut mgr = LocalSendManager::new();
        mgr.add_device(LocalDevice::new(
            "d1",
            "Phone",
            "10.0.0.1",
            DeviceType::Mobile,
        ));
        let mut done = FileTransfer::new("t1", "a", 1, "d1").unwrap();
        done.complete();
        mgr.transfers.push(done);
        mgr.start_transfer(FileTransfer::new("t2", "b", 2, "d1").unwrap())
            .unwrap();
        // Act / Assert
        assert_eq!(mgr.completed_transfers().len(), 1);
    }

    #[test]
    fn test_device_type_values_aaa() {
        // Arrange / Assert
        assert_eq!(DeviceType::Desktop, DeviceType::Desktop);
        assert_ne!(DeviceType::Mobile, DeviceType::Server);
        assert_ne!(DeviceType::Laptop, DeviceType::Desktop);
    }

    #[test]
    fn test_transfer_status_values_aaa() {
        // Arrange / Assert
        assert_eq!(TransferStatus::Pending, TransferStatus::Pending);
        assert_eq!(TransferStatus::Failed, TransferStatus::Failed);
        assert_ne!(TransferStatus::Completed, TransferStatus::Pending);
    }

    #[test]
    fn test_device_fields_preserved_aaa() {
        // Arrange / Act
        let d = LocalDevice::new("id1", "Laptop", "192.168.1.5", DeviceType::Laptop);
        // Assert
        assert_eq!(d.ip, "192.168.1.5");
        assert_eq!(d.name, "Laptop");
        assert_eq!(d.device_type, DeviceType::Laptop);
    }
}
