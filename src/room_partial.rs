//! Explicit partial admission for caller-owned room observations. Strict
//! derivation remains the default and the sole scoring engine.
use super::*;

/// Conflict prevents the affected occurrence from being scored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomConflict {
    /// The same stable game identity supplies inconsistent payloads.
    ConflictingDuplicateGame,
    /// A published round link has multiple incompatible matches.
    AmbiguousRoundReference,
    /// Both sides resolve to the same stable participant.
    SelfPairing,
    /// Both sides resolve to the same team in a team event.
    SameTeamGame,
    /// The occurrence or independently linked roster has conflicting team claims.
    ConflictingTeamAffiliation,
}

/// Original zero-based occurrence index, not a new provider game identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantinedRoomGame {
    /// Index of the unmodified source game in the observed room.
    pub occurrence_index: usize,
    /// Why the game was excluded from derived tables.
    pub reason: RoomConflict,
}

/// Source observations and separately derived, provisional tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialRoomObservation {
    /// Complete caller input in its original order and lexical representation.
    pub observed: ChessComRoom,
    /// Caller-attested identifier scope used for this derivation.
    pub game_identity_scope: RoomGameIdentityScope,
    /// Accepted-only tables. If quarantined rows exist, ranks and final team
    /// match points for affected rounds are withheld conservatively, not claimed official.
    pub tables: DerivedRoomCore,
    /// Count of source occurrences admitted, including identical repeats.
    /// This plus the quarantined count equals the original game count.
    pub accepted_occurrences: usize,
    /// Identical repeated accepted source occurrences, counted once by the
    /// strict scoring engine. Each entry is an original zero-based index.
    pub coalesced_occurrences: Vec<usize>,
    /// Ordered, bounded diagnostic per excluded original occurrence.
    pub quarantined: Vec<QuarantinedRoomGame>,
}

/// Explicit opt-in for incomplete room observations. Moves caller-owned games
/// rather than cloning their text or creating a second parser. Conflicting
/// duplicate game identities, ambiguous round links, self-pairings and same-team
/// boards are quarantined; hard resource/envelope/identity-graph errors remain
/// errors. This is experimental, not live-provider qualification.
pub fn derive_partial_chesscom_room(
    room: ChessComRoom,
    limits: &RoomLimits,
) -> Result<PartialRoomObservation, PlyResultsError> {
    derive_partial_chesscom_room_with_scope(room, limits, RoomGameIdentityScope::Room)
}

/// Explicit caller-attested identity scope for partial observation derivation.
/// Round-local scope only disambiguates distinct uniquely resolved declared
/// rounds; it never guesses from board numbers, names or unresolved links.
pub fn derive_partial_chesscom_room_with_scope(
    mut room: ChessComRoom,
    limits: &RoomLimits,
    game_identity_scope: RoomGameIdentityScope,
) -> Result<PartialRoomObservation, PlyResultsError> {
    validate(&room, limits)?;
    validate_js_numeric(&room)?;
    let mut conflicts = vec![None; room.games.len()];
    let lookup = RoundLookup::new(&room.rounds);
    // A scoped ID is disambiguated only with an explicitly asserted round
    // scope and exact unique declared round linkage. An unresolved item with
    // a repeated ID could be any of the known occurrences; quarantine all
    // conflicting members of that raw ID group rather than guessing.
    let round_keys: Vec<_> = room.games.iter().map(|g| lookup.resolve(g)).collect();
    let mut duplicate_ids =
        HashMap::<(Option<usize>, &str), (usize, bool)>::with_capacity(room.games.len());
    let scoped_identity = game_identity_scope == RoomGameIdentityScope::ResolvedRound;
    let mut raw_groups = HashMap::<&str, (usize, bool, bool, bool)>::new();
    if scoped_identity {
        raw_groups.reserve(room.games.len());
    }
    for (i, game) in room.games.iter().enumerate() {
        if let Some(id) = trimmed(game.id.as_deref()) {
            let resolved = round_keys[i].as_ref().ok().copied().flatten();
            let scoped = if game_identity_scope == RoomGameIdentityScope::ResolvedRound {
                resolved
            } else {
                None
            };
            duplicate_ids
                .entry((scoped, id))
                .and_modify(|(initial, conflict)| {
                    *conflict |= room.games[*initial] != *game;
                })
                .or_insert((i, false));
            if scoped_identity {
                raw_groups
                    .entry(id)
                    .and_modify(|(initial, differs, has_unresolved, has_resolved)| {
                        *differs |= room.games[*initial] != *game;
                        *has_unresolved |= resolved.is_none();
                        *has_resolved |= resolved.is_some();
                    })
                    .or_insert((i, false, resolved.is_none(), resolved.is_some()));
            }
        }
    }
    for (i, game) in room.games.iter().enumerate() {
        let resolved = round_keys[i].as_ref().ok().copied().flatten();
        let scoped = if game_identity_scope == RoomGameIdentityScope::ResolvedRound {
            resolved
        } else {
            None
        };
        if let Some(id) = trimmed(game.id.as_deref()) {
            let mixed_or_unresolved_conflict = game_identity_scope
                == RoomGameIdentityScope::ResolvedRound
                && raw_groups
                    .get(id)
                    .is_some_and(|(_, differs, unresolved, has_resolved)| {
                        *unresolved && (*has_resolved || *differs)
                    });
            if mixed_or_unresolved_conflict
                || duplicate_ids
                    .get(&(scoped, id))
                    .is_some_and(|(_, conflict)| *conflict)
            {
                conflicts[i] = Some(RoomConflict::ConflictingDuplicateGame);
                continue;
            }
        }
        if round_keys[i].is_err() {
            conflicts[i] = Some(RoomConflict::AmbiguousRoundReference);
        }
    }
    drop(duplicate_ids);
    drop(raw_groups);
    drop(lookup);

    // Partition without copying game payloads, keeping source ordinals.
    let n = room.games.len();
    let first_conflicts = conflicts.iter().filter(|x| x.is_some()).count();
    let mut kept_indices = Vec::with_capacity(n - first_conflicts);
    let mut excluded = Vec::with_capacity(first_conflicts);
    if first_conflicts == 0 {
        kept_indices.extend(0..n);
    } else {
        let games = std::mem::replace(&mut room.games, Vec::with_capacity(n - first_conflicts));
        for (i, game) in games.into_iter().enumerate() {
            if let Some(reason) = conflicts[i] {
                excluded.push((i, game, reason));
            } else {
                kept_indices.push(i);
                room.games.push(game);
            }
        }
    }
    // Identity graph uses only admissible retained games and roster. Reuse it
    // if no subsequent game exclusion affects the graph.
    let identities = IdentityIndex::create(&room, limits.max_players)?;
    let kind = event_kind(&room, &identities);
    let stable_affiliations =
        (kind == EventKind::Team).then(|| StableTeamAffiliations::new(&room.players));
    let mut secondary_conflicts = 0;
    for (i, game) in kept_indices.iter().copied().zip(&room.games) {
        let a = identities.resolve(&game.white);
        let b = identities.resolve(&game.black);
        let conflict = if a.is_some() && a == b {
            Some(RoomConflict::SelfPairing)
        } else if let Some(stable) = &stable_affiliations {
            match (
                stable.resolve(&game.white, game.white_team.as_deref()),
                stable.resolve(&game.black, game.black_team.as_deref()),
            ) {
                (Err(_), _) | (_, Err(_)) => Some(RoomConflict::ConflictingTeamAffiliation),
                (Ok(Some(a)), Ok(Some(b))) if key(&a) == key(&b) => {
                    Some(RoomConflict::SameTeamGame)
                }
                _ => None,
            }
        } else {
            None
        };
        if let Some(reason) = conflict {
            conflicts[i] = Some(reason);
            secondary_conflicts += 1;
        }
    }
    let final_indices = if secondary_conflicts == 0 {
        kept_indices
    } else {
        let mut final_indices = Vec::with_capacity(kept_indices.len() - secondary_conflicts);
        let games = std::mem::replace(
            &mut room.games,
            Vec::with_capacity(kept_indices.len() - secondary_conflicts),
        );
        for (i, game) in kept_indices.into_iter().zip(games) {
            if let Some(reason) = conflicts[i] {
                excluded.push((i, game, reason));
            } else {
                final_indices.push(i);
                room.games.push(game);
            }
        }
        final_indices
    };
    let identities = (secondary_conflicts == 0).then_some(identities);
    let has_conflict = !excluded.is_empty();

    // Withhold final match points only where a conflicting observation may
    // belong. A uniquely resolved round is independent from other rounds.
    // An unresolved occurrence with no reliable round identity can affect any
    // match; that case conservatively blocks all completed match claims.
    let mut completion_guard = CompletionGuard::default();
    if has_conflict && kind == EventKind::Team {
        let lookup = RoundLookup::new(&room.rounds);
        for (_, game, _) in &excluded {
            match lookup.resolve(game) {
                Ok(Some(index)) => {
                    completion_guard.blocked_rounds.insert(index);
                }
                Ok(None) => completion_guard.block_all = true,
                Err(_) => {
                    let before = completion_guard.blocked_rounds.len();
                    let mut any = false;
                    for reference in [
                        trimmed(game.round_id.as_deref()),
                        trimmed(game.round_slug.as_deref()),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        // Same precedence as strict round resolver: textual
                        // aliases outrank derived numeric labels.
                        let mut aliases = false;
                        for (i, round) in room.rounds.iter().enumerate() {
                            if trimmed(round.id.as_deref()) == Some(reference)
                                || trimmed(round.slug.as_deref()) == Some(reference)
                            {
                                aliases = true;
                                any = true;
                                completion_guard.blocked_rounds.insert(i);
                            }
                        }
                        if !aliases && let Ok(number) = reference.parse::<u32>() {
                            for (i, round) in room.rounds.iter().enumerate() {
                                if round_number(round) == Some(number) {
                                    any = true;
                                    completion_guard.blocked_rounds.insert(i);
                                }
                            }
                        }
                    }
                    if !any && completion_guard.blocked_rounds.len() == before {
                        completion_guard.block_all = true;
                    }
                }
            }
        }
    }
    // Preserve original source metadata; only the derived completeness claim
    // is changed. Individual and board scores remain admitted observations.
    let old_complete = room.complete;
    let old_tiebreaks_override = if has_conflict {
        room.complete = Some(false);
        room.tiebreaks_override.take()
    } else {
        None
    };
    let (mut tables, _) = derive_parts_with_options(
        &room,
        limits,
        DeriveOptions {
            include_supplementary: false,
            include_pairings: true,
            kind_override: has_conflict.then_some(kind),
            completion_guard: has_conflict.then_some(&completion_guard),
            stable_affiliations: stable_affiliations.as_ref(),
            identities,
            game_identity_scope,
        },
    )?;
    let accepted_occurrences = room.games.len();
    let mut known_ids = BTreeSet::new();
    let mut coalesced_occurrences = Vec::new();
    for (i, game) in final_indices.iter().copied().zip(&room.games) {
        let scope = if game_identity_scope == RoomGameIdentityScope::ResolvedRound {
            round_keys[i].as_ref().ok().copied().flatten()
        } else {
            None
        };
        if let Some(id) = trimmed(game.id.as_deref())
            && !known_ids.insert((scope, id))
        {
            coalesced_occurrences.push(i);
        }
    }
    if has_conflict {
        for row in &mut tables.standings.rows {
            row.rank = None;
            row.rank_shared = false;
        }
        warn(
            &mut tables.warnings,
            "quarantined_observations",
            "Conflicting source occurrences are excluded; derived board/individual scores are partial and ranks and affected final team match points are withheld.",
        );
        tables.derivation.complete_scope = false;
        tables
            .derivation
            .ranking_basis
            .push_str("; conflicted observations excluded, ranks withheld");
    }
    room.complete = old_complete;
    if let Some(tbo) = old_tiebreaks_override {
        room.tiebreaks_override = Some(tbo);
    }

    if !has_conflict {
        return Ok(PartialRoomObservation {
            observed: room,
            game_identity_scope,
            tables,
            accepted_occurrences,
            coalesced_occurrences,
            quarantined: Vec::new(),
        });
    }
    // Return every original observation in input order, without cloning it.
    // Sort only excluded indices; accepted indices remain monotonic.
    excluded.sort_unstable_by_key(|x| x.0);
    let accepted = final_indices
        .into_iter()
        .zip(std::mem::take(&mut room.games));
    let mut excluded = excluded.into_iter().peekable();
    let mut quarantined = Vec::new();
    room.games = Vec::with_capacity(n);
    for (index, game) in accepted {
        while excluded.peek().is_some_and(|x| x.0 < index) {
            let Some((i, g, reason)) = excluded.next() else {
                break;
            };
            quarantined.push(QuarantinedRoomGame {
                occurrence_index: i,
                reason,
            });
            room.games.push(g);
        }
        room.games.push(game);
    }
    for (i, game, reason) in excluded {
        quarantined.push(QuarantinedRoomGame {
            occurrence_index: i,
            reason,
        });
        room.games.push(game);
    }
    Ok(PartialRoomObservation {
        observed: room,
        game_identity_scope,
        tables,
        accepted_occurrences,
        coalesced_occurrences,
        quarantined,
    })
}

/// Bounded caller JSON with explicitly attested game ID scope.
#[cfg(feature = "room-json")]
pub fn derive_partial_chesscom_room_json_with_scope(
    bytes: &[u8],
    limits: &RoomLimits,
    scope: RoomGameIdentityScope,
) -> Result<PartialRoomObservation, PlyResultsError> {
    derive_partial_chesscom_room_with_scope(decode_room_json(bytes, limits)?, limits, scope)
}

/// Bounded caller JSON with the conservative default room identity scope.
#[cfg(feature = "room-json")]
pub fn derive_partial_chesscom_room_json(
    bytes: &[u8],
    limits: &RoomLimits,
) -> Result<PartialRoomObservation, PlyResultsError> {
    derive_partial_chesscom_room_with_scope(
        decode_room_json(bytes, limits)?,
        limits,
        RoomGameIdentityScope::Room,
    )
}
