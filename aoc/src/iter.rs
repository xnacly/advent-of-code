/// n^K ordered tuples with repetition, see [CartesianIter]
mod cartesian;
/// n choose K unordered combinations, see [UnorderedCombinationsIter]
mod combinations;

pub use cartesian::CartesianIter;
pub use combinations::UnorderedCombinationsIter;
