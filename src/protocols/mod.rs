//! Terminal backends other than SSH, plus the local line discipline they
//! share with it.

pub mod ldisc;
pub mod serial;
pub mod telnet;
