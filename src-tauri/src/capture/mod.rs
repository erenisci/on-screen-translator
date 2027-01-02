//! Screen capture: topology, the single frame grab, and the coordinate space
//! everything downstream depends on.

pub mod dpi;
pub mod geometry;
pub mod grab;
pub mod monitors;

pub use geometry::Rect;
pub use grab::{BgraImage, Room};
pub use monitors::{MonitorInfo, Topology};
