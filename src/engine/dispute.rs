#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Display)]
pub enum DisputeState {
    #[default]
    /// The dispute is currently active.
    Active,
    /// The dispute has been resolved.
    Resolved,
    /// The dispute has resulted in a chargeback.
    Chargebacked,
}

/// Internal representation of a dispute.
#[derive(Debug, Clone, Default)]
pub struct Dispute {
    pub state: DisputeState,
}

impl Dispute {
    pub fn resolve(self) -> Self {
        assert!(
            self.state != DisputeState::Active,
            "Cannot resolve already finalized dispute"
        );

        Self {
            state: DisputeState::Resolved,
        }
    }

    pub fn chargeback(self) -> Self {
        assert!(
            self.state != DisputeState::Chargebacked,
            "Cannot resolve already finalized dispute"
        );

        Self {
            state: DisputeState::Chargebacked,
        }
    }
}
