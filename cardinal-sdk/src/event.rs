use crate::{EventFlag, FSEventStreamEventId, ScanType};
use std::{
    ffi::{CStr, OsStr},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct FsEvent {
    /// The path of this event.
    pub path: PathBuf,
    /// The event type.
    pub flag: EventFlag,
    /// The event id.
    pub id: FSEventStreamEventId,
}

impl FsEvent {
    pub(crate) unsafe fn from_raw(path: *const i8, flag: u32, id: u64) -> Self {
        let path = unsafe { CStr::from_ptr(path) };
        let path = OsStr::from_bytes(path.to_bytes());
        let path = PathBuf::from(path);
        let flag = EventFlag::from_bits_truncate(flag);
        FsEvent { path, flag, id }
    }

    pub fn should_rescan(&self, root: &Path) -> bool {
        match self.flag.scan_type() {
            ScanType::ReScan => true,
            // [port:cardisoft/62a0d40] FSEvents 在事件丢失时会往 `/` 报一条
            // dropped 事件，与 watch root 是什么无关。不认这条的话：① 该触发的
            // 全盘重扫没触发；② `/` 会被当成普通增量路径送去 scan_path_recursive，
            // 而那里 parent().expect() 对 `/` 拿到 None，直接 panic 掉后台线程。
            ScanType::SingleNode | ScanType::Folder => {
                self.path == root || self.path == Path::new("/")
            }
            ScanType::Nop => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_should_rescan() {
        let root = std::path::Path::new("/root");

        // ReScan always true
        let event = FsEvent {
            path: PathBuf::from("/root/file"),
            flag: EventFlag::RootChanged,
            id: 1,
        };
        assert!(event.should_rescan(root));

        // SingleNode at root true
        let event = FsEvent {
            path: PathBuf::from("/root"),
            flag: EventFlag::ItemModified | EventFlag::ItemIsFile,
            id: 1,
        };
        assert!(event.should_rescan(root));

        // SingleNode not at root false
        let event = FsEvent {
            path: PathBuf::from("/root/sub/file"),
            flag: EventFlag::ItemModified | EventFlag::ItemIsFile,
            id: 1,
        };
        assert!(!event.should_rescan(root));

        // Nop false
        let event = FsEvent {
            path: PathBuf::from("/root/file"),
            flag: EventFlag::HistoryDone,
            id: 1,
        };
        assert!(!event.should_rescan(root));
    }
}
