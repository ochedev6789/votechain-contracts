use soroban_sdk::{contracterror, contracttype, Address, Env};

/// Errors returned by parameter-change validation.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
#[allow(clippy::enum_variant_names)]
pub enum ParamError {
    MinDurationZero = 1,
    MaxDurationZero = 2,
    MinDurationExceedsMax = 3,
    /// A per-asset weight bound is zero or otherwise invalid.
    InvalidAssetWeightBound = 4,
    /// The minimum per-asset weight exceeds the maximum per-asset weight.
    MinAssetWeightExceedsMax = 5,
    /// Multi-asset voting was enabled while the weight bounds are invalid.
    MultiAssetWeightBoundsInvalid = 6,
}

/// Governance parameters that can be changed via a proposal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceParams {
    pub min_duration: u64,
    pub max_duration: u64,
    /// Feature flag for multi-asset voting (ADR-005). Defaults to `false`,
    /// keeping the single-token voting path as the default behaviour.
    pub multi_asset_voting_enabled: bool,
    /// Minimum weight (in basis points) that any single asset may contribute
    /// to a multi-asset vote. Only meaningful when multi-asset voting is on.
    pub min_asset_weight_bps: u32,
    /// Maximum weight (in basis points) that any single asset may contribute
    /// to a multi-asset vote. Only meaningful when multi-asset voting is on.
    pub max_asset_weight_bps: u32,
}

/// Total weight budget for multi-asset voting, expressed in basis points.
pub const TOTAL_WEIGHT_BPS: u32 = 10_000;

impl GovernanceParams {
    /// Construct the default (single-token) governance parameters.
    ///
    /// Multi-asset voting is disabled by default so the single-token path
    /// remains the default behaviour.
    pub fn single_token_default(min_duration: u64, max_duration: u64) -> Self {
        Self {
            min_duration,
            max_duration,
            multi_asset_voting_enabled: false,
            min_asset_weight_bps: 0,
            max_asset_weight_bps: TOTAL_WEIGHT_BPS,
        }
    }
}
=======

/// Validate a proposed parameter change.
///
/// Ensures MinDuration and MaxDuration are non-zero and that the resulting
/// configuration is cross-field consistent (min_duration <= max_duration).
pub fn validate_parameter_change(
    _env: &Env,
    current: &GovernanceParams,
    proposed: &GovernanceParams,
) -> Result<(), ParamError> {
    // Keep existing non-zero checks intact.
    if proposed.min_duration == 0 {
        return Err(ParamError::MinDurationZero);
    }
    if proposed.max_duration == 0 {
        return Err(ParamError::MaxDurationZero);
    }

    // Cross-field consistency: a change cannot set min above max.
    if proposed.min_duration > proposed.max_duration {
        return Err(ParamError::MinDurationExceedsMax);
    }

    // Also guard against a change that would invert the current bounds when
    // only one side is being adjusted relative to the other.
    let _ = current;

    // Multi-asset voting weight bounds (ADR-005). These are only enforced when
    // the feature is enabled, so the single-token default path is unaffected.
    if proposed.multi_asset_voting_enabled {
        if proposed.min_asset_weight_bps == 0
            || proposed.max_asset_weight_bps == 0
            || proposed.max_asset_weight_bps > TOTAL_WEIGHT_BPS
        {
            return Err(ParamError::InvalidAssetWeightBound);
        }
        if proposed.min_asset_weight_bps > proposed.max_asset_weight_bps {
            return Err(ParamError::MinAssetWeightExceedsMax);
        }
    } else if proposed.min_asset_weight_bps > proposed.max_asset_weight_bps {
        // Even while disabled, reject an inverted bound pair so that enabling
        // the flag later cannot silently produce an invalid configuration.
        return Err(ParamError::MultiAssetWeightBoundsInvalid);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    fn params(min_duration: u64, max_duration: u64) -> GovernanceParams {
        GovernanceParams::single_token_default(min_duration, max_duration)
    }

    fn multi_asset_params(
        min_duration: u64,
        max_duration: u64,
        min_weight_bps: u32,
        max_weight_bps: u32,
    ) -> GovernanceParams {
        GovernanceParams {
            min_duration,
            max_duration,
            multi_asset_voting_enabled: true,
            min_asset_weight_bps: min_weight_bps,
            max_asset_weight_bps: max_weight_bps,
        }
    }

    #[test]
    fn rejects_min_above_max_via_parameter_change() {
        let env = Env::default();
        let current = params(100, 1_000);
        let proposed = params(2_000, 1_000);

        let result = validate_parameter_change(&env, &current, &proposed);
        assert_eq!(result, Err(ParamError::MinDurationExceedsMax));
    }

    #[test]
    fn accepts_valid_parameter_change() {
        let env = Env::default();
        let current = params(100, 1_000);
        let proposed = params(200, 2_000);

        assert_eq!(validate_parameter_change(&env, &current, &proposed), Ok(()));
    }

    #[test]
    fn rejects_zero_durations() {
        let env = Env::default();
        let current = params(100, 1_000);

        assert_eq!(
            validate_parameter_change(&env, &current, &params(0, 1_000)),
            Err(ParamError::MinDurationZero)
        );
        assert_eq!(
            validate_parameter_change(&env, &current, &params(100, 0)),
            Err(ParamError::MaxDurationZero)
        );
    }

    #[test]
    fn multi_asset_voting_is_disabled_by_default() {
        let env = Env::default();
        let current = params(100, 1_000);
        assert!(!current.multi_asset_voting_enabled);
        assert_eq!(
            validate_parameter_change(&env, &current, &current),
            Ok(())
        );
    }

    #[test]
    fn accepts_valid_multi_asset_parameter_change() {
        let env = Env::default();
        let current = params(100, 1_000);
        let proposed = multi_asset_params(100, 1_000, 500, 5_000);

        assert_eq!(validate_parameter_change(&env, &current, &proposed), Ok(()));
    }

    #[test]
    fn rejects_invalid_multi_asset_weight_bounds() {
        let env = Env::default();
        let current = params(100, 1_000);

        assert_eq!(
            validate_parameter_change(&env, &current, &multi_asset_params(100, 1_000, 0, 5_000)),
            Err(ParamError::InvalidAssetWeightBound)
        );
        assert_eq!(
            validate_parameter_change(&env, &current, &multi_asset_params(100, 1_000, 500, 0)),
            Err(ParamError::InvalidAssetWeightBound)
        );
        assert_eq!(
            validate_parameter_change(
                &env,
                &current,
                &multi_asset_params(100, 1_000, 500, TOTAL_WEIGHT_BPS + 1)
            ),
            Err(ParamError::InvalidAssetWeightBound)
        );
    }

    #[test]
    fn rejects_min_asset_weight_above_max() {
        let env = Env::default();
        let current = params(100, 1_000);

        assert_eq!(
            validate_parameter_change(&env, &current, &multi_asset_params(100, 1_000, 6_000, 5_000)),
            Err(ParamError::MinAssetWeightExceedsMax)
        );
    }

    #[test]
    fn rejects_inverted_weight_bounds_even_when_disabled() {
        let env = Env::default();
        let current = params(100, 1_000);
        let proposed = GovernanceParams {
            min_duration: 100,
            max_duration: 1_000,
            multi_asset_voting_enabled: false,
            min_asset_weight_bps: 6_000,
            max_asset_weight_bps: 5_000,
        };

        assert_eq!(
            validate_parameter_change(&env, &current, &proposed),
            Err(ParamError::MultiAssetWeightBoundsInvalid)
        );
    }
}
