//! Generic container that owns a validator and an indexer; no cross-wiring.

use std::fmt;

use crate::{Indexer, InfraError, ProcBackend, Validator};

/// A simple owner of a validator + indexer pair.
///
/// This type is intentionally dumb: it does not perform wiring by itself.
/// Do wiring in the `zcash-services-services` crate (e.g., set ports/paths on configs),
/// then launch the pair and put them in a `LocalNet`.
pub struct LocalNet<I, V, B>
where
    I: Indexer<B>,
    V: Validator<B>,
    B: ProcBackend,
{
    indexer: I,
    validator: V,
    _b: std::marker::PhantomData<B>,
}

impl<I, V, B> LocalNet<I, V, B>
where
    I: Indexer<B>,
    V: Validator<B>,
    B: ProcBackend,
{
    /// Construct from already-launched services.
    pub fn new(indexer: I, validator: V) -> Self {
        Self {
            indexer,
            validator,
            _b: Default::default(),
        }
    }

    /// Launch both services using their configs and a backend.
    ///
    /// Note: this does *no* cross-wiring. Do any required mutation of
    /// `indexer_cfg` based on the validator in your services crate.
    pub async fn launch(
        indexer_cfg: I::Config,
        validator_cfg: V::Config,
        backend: &B,
    ) -> Result<Self, InfraError> {
        let validator = V::launch(validator_cfg, backend).await?;
        let indexer = I::launch(indexer_cfg, backend).await?;
        Ok(Self::new(indexer, validator))
    }

    /// Access the indexer.
    pub fn indexer(&self) -> &I {
        &self.indexer
    }
    /// Mutable access to the indexer.
    pub fn indexer_mut(&mut self) -> &mut I {
        &mut self.indexer
    }
    /// Access the validator.
    pub fn validator(&self) -> &V {
        &self.validator
    }
    /// Mutable access to the validator.
    pub fn validator_mut(&mut self) -> &mut V {
        &mut self.validator
    }
}

impl<I, V, B> fmt::Debug for LocalNet<I, V, B>
where
    I: Indexer<B>,
    V: Validator<B>,
    B: ProcBackend,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalNet")
            .field("indexer_port", &self.indexer().port())
            .field("validator_rpc_port", &self.validator().rpc_port())
            .finish()
    }
}
