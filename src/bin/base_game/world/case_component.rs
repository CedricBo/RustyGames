#[derive(Clone, Eq, Hash, PartialEq, Debug)]
pub enum CaseComponent {
    IRON,
    COPPER,
    SILVER,
    GOLD,
    MAGNESIUM,
    COAL,
    ALUMINIUM,
    SIZE // DO NOT USE
}

impl From<usize> for CaseComponent {
    fn from(value: usize) -> Self {
        match value {
            0 => CaseComponent::IRON,
            1 => CaseComponent::COPPER,
            2 => CaseComponent::SILVER,
            3 => CaseComponent::GOLD,
            4 => CaseComponent::MAGNESIUM,
            5 => CaseComponent::COAL,
            6 => CaseComponent::ALUMINIUM,
            _ => panic!("Invalid usize value for CaseComponent: {}", value),
        }
    }
}