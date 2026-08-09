// Re-export the entire contract crate so test modules can use `use crate::*`
// or `use subscription_vault::*` interchangeably.
pub use subscription_vault::*;

// ── Test utilities ────────────────────────────────────────────────────────────
#[cfg(test)]
mod test_utils;

// ── Unit test modules (migrated from the contract crate) ─────────────────────
#[cfg(test)]
mod test;
#[cfg(test)]
mod test_helpers;
#[cfg(test)]
mod test_cancellation_escrow;
#[cfg(test)]
mod test_usage_limits_required;
#[cfg(test)]
mod test_charge_invariants;
#[cfg(test)]
mod test_metadata_signed;
#[cfg(test)]
mod test_scheduled_cancel;
#[cfg(test)]
mod test_subscriber_active_cap;
#[cfg(test)]
mod test_statement_compaction;
#[cfg(test)]
mod test_billing_period_snapshots;
#[cfg(test)]
mod test_merchant_full_drain;
#[cfg(test)]
mod test_validation;
#[cfg(test)]
mod test_emergency_withdraw;
#[cfg(test)]
mod test_abi_validators_integration;
#[cfg(test)]
mod test_coupon;
#[cfg(test)]
mod test_bulk_admin_ops;
#[cfg(test)]
mod test_auto_pause;
#[cfg(test)]
mod test_grace_buyout;
#[cfg(test)]
mod test_subscription_transfer;
#[cfg(test)]
mod test_merchant_whitelist;
#[cfg(test)]
mod test_split_billing;
#[cfg(test)]
mod test_merchant_vacation;
#[cfg(test)]
mod test_emergency_stop_view_surface;
#[cfg(test)]
mod test_admin_rotation_two_step;
#[cfg(test)]
mod test_admin_transfer_auth;
#[cfg(test)]
mod test_auth_fuzz;
#[cfg(test)]
mod test_auto_renew;
#[cfg(test)]
mod test_charge_event_exclusivity;
#[cfg(test)]
mod test_config_migration;
#[cfg(test)]
mod test_datakey_layout;
#[cfg(test)]
mod test_decimal_normalization;
#[cfg(test)]
mod test_delegated_payer;
#[cfg(test)]
mod test_dispute_matrix;
#[cfg(test)]
mod test_emergency_stop_lifetime_caps;
#[cfg(test)]
mod test_emergency_stop_matrix;
#[cfg(test)]
mod test_expiration;
#[cfg(test)]
mod test_fee_routing_dust;
#[cfg(test)]
mod test_governance;
#[cfg(test)]
mod test_idempotency_keys;
#[cfg(test)]
mod test_insufficient_balance;
#[cfg(test)]
mod test_interval_boundary;
#[cfg(test)]
mod test_merchant_fee_override;
#[cfg(test)]
mod test_merchant_sub_accounts;
#[cfg(test)]
mod test_merchant_tags;
#[cfg(test)]
mod test_multi_token_isolation;
#[cfg(test)]
mod test_nonce_domains;
#[cfg(test)]
mod test_operator;
#[cfg(test)]
mod test_oracle_liveness;
#[cfg(test)]
mod test_payout_schedule;
#[cfg(test)]
mod test_proration_fuzz;
#[cfg(test)]
mod test_query_performance;
#[cfg(test)]
mod test_recovery;
#[cfg(test)]
mod test_reentrancy_invariants;
#[cfg(test)]
mod test_referral_self;
#[cfg(test)]
mod test_require_auth;
#[cfg(test)]
mod test_security;
#[cfg(test)]
mod test_subscriber_active_cap;
#[cfg(test)]
mod test_subscription_status_transitions;
#[cfg(test)]
mod test_usage_limits_required;
#[cfg(test)]
mod test_withdraw_charge_chaos;
