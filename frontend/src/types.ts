// Copyright 2024 VoteChain Contributors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

export type ProposalState = 'Active' | 'Passed' | 'Rejected' | 'Executed' | 'Cancelled';

/** Kinds of governance events surfaced on the governance calendar (#797). */
export type GovernanceEventType = 'creation' | 'voting-start' | 'voting-end' | 'activation';

/**
 * A single entry on the governance calendar, derived from indexer-backed
 * proposal data. `timestamp` is an ISO-8601 string so it can be rendered in
 * any user-selected time zone.
 */
export interface GovernanceEvent {
  /** Stable identifier, e.g. `${proposalId}:${eventType}` */
  id: string;
  /** Proposal this event belongs to; used to link to proposal details. */
  proposalId: string;
  eventType: GovernanceEventType;
  /** ISO-8601 timestamp of the event. */
  timestamp: string;
  title: string;
  /** Current state of the related proposal, used for status filtering. */
  status: ProposalState;
}

/**
 * Raw on-chain proposal struct as returned by the Stellar governance contract.
 * Used by the proposals page renderer (proposals.ts).
 */
export interface RawProposal {
  /** Numeric proposal ID from the contract */
  id: number;
  title: string;
  proposer: string;
  description: string;
  votes_yes: number;
  votes_no: number;
  votes_abstain: number;
  quorum: number;
  /** Unix timestamp (seconds) */
  start_time: number;
  /** Unix timestamp (seconds) */
  end_time: number;
  state: ProposalState;
  /** Unix timestamp (seconds); 0 if not applicable */
  execute_after: number;
}

export interface VoteRecord {
  address: string;
  type: 'For' | 'Against' | 'Abstain';
  weight: number;
  votedAt: string;
  /**
   * Optional off-chain comment reference (IPFS CID) the voter attached to
   * explain their rationale. Not validated on-chain — see issue #103.
   */
  commentHash?: string | null;
  /**
   * When this vote's weight was claimed on behalf of `address` by a delegate
   * (via `cast_vote_with_delegators`), this holds the delegate's address
   * that cast the vote. `null`/absent means `address` voted directly (#329).
   */
  viaDelegate?: string | null;
}

/**
 * Payload describing a parameter change proposal created via
 * `create_parameter_change_proposal`. Used to render a before/after diff
 * on the proposal detail page (#693).
 */
export interface ParameterChangePayload {
  /** Config key that will be updated. */
  configKey: string;
  /** Value of the config key before the proposal executes. */
  currentValue: string;
  /** Value the config key will be set to once the proposal executes. */
  proposedValue: string;
}

export interface Proposal {
  id: string;
  title: string;
  description: string;
  /** Optional proposal categories used by the frontend tag filter. */
  tags?: string[];
  /** Address of the account that created the proposal. */
  proposer: string;
  state: ProposalState;
  createdAt: string;
  /** ISO-8601 timestamp when voting opens; falls back to `createdAt` if absent. */
  votingStartAt?: string;
  /** ISO-8601 timestamp when voting closes. */
  endAt: string;
  /**
   * ISO-8601 timestamp when a passed parameter change takes effect
   * (on-chain `execute_after`); absent when not applicable.
   */
  activationAt?: string;
  /** Minimum total vote weight required for the proposal to be finalisable. */
  quorum: number;
  votesCount: number;
  totalWeight: number;
  votes: VoteRecord[];
  /**
   * Present when this proposal is a parameter change proposal; describes the
   * config key and its current vs. proposed value (#693).
   */
  parameterChange?: ParameterChangePayload | null;
}

/**
 * Stable identifier for a voter badge. Badge definitions (name, description,
 * icon, criteria) live in `frontend/src/badges.ts` and are documented in
 * `docs/leaderboard-badges.md`.
 */
export type BadgeId =
  | 'top-1-percent'
  | 'top-10-percent'
  | 'most-active'
  | 'streak-7'
  | 'streak-30'
  | 'first-vote'
  | 'proposal-maker'
  | 'delegate';

/**
 * A badge awarded to a voter. `earnedAt` is an ISO-8601 timestamp; it may be
 * absent for badges that are derived from current standing (e.g. tier badges).
 */
export interface Badge {
  id: BadgeId;
  /** Human-readable badge name, e.g. "Top 1%". */
  name: string;
  /** Short description of what the badge represents. */
  description: string;
  /** Emoji or icon key used by the UI. */
  icon: string;
  /** ISO-8601 timestamp when the badge was earned, if applicable. */
  earnedAt?: string | null;
}

/**
 * Leaderboard tier derived from a voter's rank and participation.
 * Ordered from highest to lowest standing.
 */
export type VoterTier = 'diamond' | 'gold' | 'silver' | 'bronze';

/** A single entry on the voter leaderboard. */
export interface LeaderboardEntry {
  /** 1-based rank on the leaderboard. */
  rank: number;
  address: string;
  /** Optional display name / alias for the voter. */
  displayName?: string | null;
  /** Total vote weight accumulated across all proposals. */
  totalWeight: number;
  /** Number of proposals the voter has participated in. */
  votesCast: number;
  /** Current consecutive-participation streak, in days. */
  participationStreak: number;
  tier: VoterTier;
  badges: Badge[];
}

/** A single historical vote made by a voter, for the profile page. */
export interface VoterHistoryEntry {
  proposalId: string;
  proposalTitle: string;
  type: VoteRecord['type'];
  weight: number;
  votedAt: string;
  /** Final state of the proposal at the time of viewing, if known. */
  proposalState?: ProposalState;
}

/** Full voter profile shown on the voter profile page. */
export interface VoterProfile {
  address: string;
  displayName?: string | null;
  /** 1-based leaderboard rank, if the voter is ranked. */
  rank?: number | null;
  tier: VoterTier;
  totalWeight: number;
  votesCast: number;
  /** Current consecutive-participation streak, in days. */
  participationStreak: number;
  /** Longest participation streak ever achieved, in days. */
  longestStreak: number;
  /** ISO-8601 timestamp of the voter's first recorded vote. */
  firstVotedAt?: string | null;
  /** ISO-8601 timestamp of the voter's most recent vote. */
  lastVotedAt?: string | null;
  badges: Badge[];
  history: VoterHistoryEntry[];
}
