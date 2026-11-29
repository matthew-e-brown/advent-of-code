#[rustfmt::skip]
mod inner {
    #[cfg(feature = "node-idx-usize")]       pub type NodeInner = usize;
    #[cfg(feature = "col-idx-usize")]        pub type ColInner = usize;
    #[cfg(feature = "row-idx-usize")]        pub type RowInner = usize;
    #[cfg(not(feature = "node-idx-usize"))]  pub type NodeInner = u32;
    #[cfg(not(feature = "col-idx-usize"))]   pub type ColInner = u32;
    #[cfg(not(feature = "row-idx-usize"))]   pub type RowInner = u32;
}

use inner::*;

/// A new-type wrapper for an index in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct NodeIndex(NodeInner);

/// An index for a column in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct ColIndex(ColInner);

/// An index for a row in a DLX [`Matrix`][super::Matrix].
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub(super) struct RowIndex(RowInner);

impl NodeIndex {
    pub const ROOT: NodeIndex = NodeIndex(0);
    pub const MAX: NodeIndex = NodeIndex(NodeInner::MAX);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

impl ColIndex {
    pub const NONE: ColIndex = ColIndex(ColInner::MAX);
    pub const MAX: ColIndex = ColIndex(ColInner::MAX - 1);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

impl RowIndex {
    pub const NONE: RowIndex = RowIndex(RowInner::MAX);
    pub const MAX: RowIndex = RowIndex(RowInner::MAX - 1);

    pub const fn to_usize(self) -> usize {
        self.0 as usize
    }

    pub fn from_usize(i: usize) -> Self {
        match Self::try_from(i) {
            Ok(x) => x,
            Err(e) => panic!("{e}"),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("node index exceeded maximum allowed value")]
pub struct NodeOverflow;

#[derive(Debug, thiserror::Error)]
#[error("column index exceeded maximum allowed value")]
pub struct ColOverflow;

#[derive(Debug, thiserror::Error)]
#[error("row index exceeded maximum allowed value")]
pub struct RowOverflow;

impl TryFrom<usize> for NodeIndex {
    type Error = NodeOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as NodeInner))
        } else {
            Err(NodeOverflow)
        }
    }
}

impl TryFrom<usize> for ColIndex {
    type Error = ColOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as ColInner))
        } else {
            Err(ColOverflow)
        }
    }
}

impl TryFrom<usize> for RowIndex {
    type Error = RowOverflow;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value <= (Self::MAX.0 as usize) {
            Ok(Self(value as RowInner))
        } else {
            Err(RowOverflow)
        }
    }
}

impl From<NodeIndex> for usize {
    fn from(value: NodeIndex) -> Self {
        value.to_usize()
    }
}

impl From<ColIndex> for usize {
    fn from(value: ColIndex) -> Self {
        value.to_usize()
    }
}

impl From<RowIndex> for usize {
    fn from(value: RowIndex) -> Self {
        value.to_usize()
    }
}
