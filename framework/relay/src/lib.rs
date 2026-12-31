//! A follower of workerd's objects (ADR 56), which workerd itself does not have. It takes each change as
//! workerd cuts it from SQLite's log, says that it has it once that is on its disk, and forgets it when S3
//! has it, in both regions if there are two.
pub mod copy;
pub mod disk;
pub mod gone;
pub mod home;
pub mod http;
pub mod key;
pub mod login;
pub mod outside;
pub mod relay;
pub mod room;
pub mod rules;
pub mod upload;
