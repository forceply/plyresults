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
    /// Scalar/nested player IDs or cross-observation identity bindings conflict.
    ConflictingPlayerIdentity,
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
    validate_with_mode(&room, limits, false)?;
    validate_js_numeric(&room)?;
    // An internally inconsistent declared roster cannot be safely repaired by
    // quarantining games; fail loudly instead of choosing an arbitrary anchor.
    let multiple_claims = |p: &ChessComPlayer, scalar_id: Option<&str>| {
        usize::from(trimmed(Some(&p.username)).is_some())
            + usize::from(valid_fide(p.fide_id.as_deref()).is_some())
            + usize::from(
                trimmed(p.id.as_deref())
                    .or_else(|| trimmed(scalar_id))
                    .is_some(),
            )
            > 1
    };
    if room.players.iter().any(|p| multiple_claims(p, None)) {
        let roster_only = ChessComRoom {
            players: room.players.clone(),
            ..Default::default()
        };
        IdentityIndex::create(&roster_only, limits.max_players)?;
    }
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
            continue;
        }
        let side_conflict = |scalar: Option<&str>, nested: Option<&str>| matches!((trimmed(scalar), trimmed(nested)), (Some(a), Some(b)) if a != b);
        if side_conflict(game.white_id.as_deref(), game.white.id.as_deref())
            || side_conflict(game.black_id.as_deref(), game.black.id.as_deref())
        {
            conflicts[i] = Some(RoomConflict::ConflictingPlayerIdentity);
        }
    }
    drop(duplicate_ids);
    drop(raw_groups);
    drop(lookup);

    // Order-independent identity-graph conflict quarantine anchored on roster.
    // Any game asserting an edge that contradicts the declared roster OR participates
    // in a contradictory/transitive multi-identity component across games is
    // quarantined without first-wins or silent merging.
    let quarantine_identity_conflicts =
        |room_ref: &ChessComRoom, conflicts: &mut [Option<RoomConflict>]| {
            #[derive(Clone, Hash, PartialEq, Eq)]
            enum IdNode {
                User(String),
                Pid(String),
                Fide(String),
            }
            fn extract_nodes(
                p: &ChessComPlayer,
                source_label: Option<&str>,
                scalar_id: Option<&str>,
            ) -> Vec<IdNode> {
                if is_explicit_bye_player(p, source_label) {
                    return Vec::new();
                }
                let mut nodes = Vec::with_capacity(3);
                if let Some(u) = trimmed(Some(&p.username)) {
                    nodes.push(IdNode::User(folded(u).into_owned()));
                }
                if let Some(pid) = trimmed(p.id.as_deref()).or_else(|| trimmed(scalar_id)) {
                    nodes.push(IdNode::Pid(pid.to_owned()));
                }
                if let Some(fide) = valid_fide(p.fide_id.as_deref()) {
                    nodes.push(IdNode::Fide(fide.to_owned()));
                }
                nodes
            }
            struct Dsu {
                parent: Vec<usize>,
            }
            impl Dsu {
                fn new(n: usize) -> Self {
                    Self {
                        parent: (0..n).collect(),
                    }
                }
                fn find(&mut self, mut x: usize) -> usize {
                    while self.parent[x] != x {
                        let p = self.parent[x];
                        self.parent[x] = self.parent[p];
                        x = p;
                    }
                    x
                }
                fn union(&mut self, a: usize, b: usize) {
                    let ra = self.find(a);
                    let rb = self.find(b);
                    if ra != rb {
                        self.parent[rb] = ra;
                    }
                }
            }
            fn check_graph(
                roster: &[ChessComPlayer],
                games: &[ChessComRoomGame],
                conflicts: &[Option<RoomConflict>],
            ) -> Vec<usize> {
                let mut node_id: HashMap<IdNode, usize> = HashMap::new();
                let mut node_kind: Vec<u8> = Vec::new();
                let mut roster_groups: Vec<Vec<usize>> = Vec::new();
                let intern =
                    |n: IdNode, map: &mut HashMap<IdNode, usize>, kinds: &mut Vec<u8>| -> usize {
                        if let Some(&id) = map.get(&n) {
                            id
                        } else {
                            let id = kinds.len();
                            let k = match n {
                                IdNode::User(_) => 0,
                                IdNode::Pid(_) => 1,
                                IdNode::Fide(_) => 2,
                            };
                            kinds.push(k);
                            map.insert(n, id);
                            id
                        }
                    };
                for p in roster {
                    let nodes = extract_nodes(p, None, None);
                    if nodes.len() > 1 {
                        roster_groups.push(
                            nodes
                                .into_iter()
                                .map(|n| intern(n, &mut node_id, &mut node_kind))
                                .collect(),
                        );
                    } else if let Some(n) = nodes.into_iter().next() {
                        intern(n, &mut node_id, &mut node_kind);
                    }
                }
                let mut obs_groups: Vec<(usize, Vec<usize>)> = Vec::new();
                for (gi, g) in games.iter().enumerate() {
                    if conflicts[gi].is_some() {
                        continue;
                    }
                    let meta = g.metadata.as_ref();
                    for (p, lbl, sid) in [
                        (
                            &g.white,
                            meta.and_then(|m| m.source_white_name.as_deref()),
                            g.white_id.as_deref(),
                        ),
                        (
                            &g.black,
                            meta.and_then(|m| m.source_black_name.as_deref()),
                            g.black_id.as_deref(),
                        ),
                    ] {
                        let nodes = extract_nodes(p, lbl, sid);
                        if !nodes.is_empty() {
                            obs_groups.push((
                                gi,
                                nodes
                                    .into_iter()
                                    .map(|n| intern(n, &mut node_id, &mut node_kind))
                                    .collect(),
                            ));
                        }
                    }
                }
                // First: detect any game observation that directly conflicts with the roster anchor alone.
                let mut bad_games = BTreeSet::new();
                let mut roster_dsu = Dsu::new(node_kind.len());
                for grp in &roster_groups {
                    for &x in &grp[1..] {
                        roster_dsu.union(grp[0], x);
                    }
                }
                let mut roster_comp_masks: HashMap<usize, [Option<usize>; 3]> = HashMap::new();
                for grp in &roster_groups {
                    for &id in grp {
                        let root = roster_dsu.find(id);
                        let entry = roster_comp_masks.entry(root).or_insert([None, None, None]);
                        entry[node_kind[id] as usize] = Some(id);
                    }
                }
                let mut roster_singleton_nodes = BTreeSet::new();
                for p in roster {
                    for n in extract_nodes(p, None, None) {
                        if let Some(&id) = node_id.get(&n) {
                            roster_singleton_nodes.insert(id);
                        }
                    }
                }
                for (gi, grp) in &obs_groups {
                    let mut seen_kinds: [Option<usize>; 3] = [None, None, None];
                    let mut clash = false;
                    for &id in grp {
                        let root = roster_dsu.find(id);
                        let k = node_kind[id] as usize;
                        if let Some(prev) = seen_kinds[k]
                            && prev != id
                        {
                            clash = true;
                            break;
                        }
                        seen_kinds[k] = Some(id);
                        if roster_singleton_nodes.contains(&id)
                            && let Some(anchor) = roster_comp_masks.get(&root)
                        {
                            for &other in grp {
                                let ok = node_kind[other] as usize;
                                if let Some(expected) = anchor[ok]
                                    && expected != other
                                {
                                    clash = true;
                                    break;
                                }
                            }
                        }
                        if clash {
                            break;
                        }
                    }
                    if clash {
                        bad_games.insert(*gi);
                        continue;
                    }
                    // Check two distinct roster-anchored components linked by the same game observation
                    let mut roots = BTreeSet::new();
                    for &id in grp {
                        if roster_singleton_nodes.contains(&id) {
                            roots.insert(roster_dsu.find(id));
                        }
                    }
                    if roots.len() > 1 {
                        bad_games.insert(*gi);
                    }
                }
                if !bad_games.is_empty() {
                    return bad_games.into_iter().collect();
                }
                // Second: union all surviving observations + roster; poison EVERY game touching a conflicted component.
                let mut dsu = Dsu::new(node_kind.len());
                for grp in &roster_groups {
                    for &x in &grp[1..] {
                        dsu.union(grp[0], x);
                    }
                }
                for (_, grp) in &obs_groups {
                    for &x in &grp[1..] {
                        dsu.union(grp[0], x);
                    }
                }
                let mut comp_kinds: HashMap<usize, [Option<usize>; 3]> = HashMap::new();
                let mut bad_comps = BTreeSet::new();
                for grp in roster_groups
                    .iter()
                    .chain(obs_groups.iter().map(|(_, g)| g))
                {
                    for &id in grp {
                        let root = dsu.find(id);
                        let k = node_kind[id] as usize;
                        let entry = comp_kinds.entry(root).or_insert([None, None, None]);
                        if let Some(existing) = entry[k] {
                            if existing != id {
                                bad_comps.insert(root);
                            }
                        } else {
                            entry[k] = Some(id);
                        }
                    }
                }
                if bad_comps.is_empty() {
                    return Vec::new();
                }
                for (gi, grp) in &obs_groups {
                    if grp.iter().any(|&id| bad_comps.contains(&dsu.find(id))) {
                        bad_games.insert(*gi);
                    }
                }
                bad_games.into_iter().collect()
            }
            loop {
                let newly_bad = check_graph(&room_ref.players, &room_ref.games, conflicts);
                if newly_bad.is_empty() {
                    break;
                }
                for gi in newly_bad {
                    conflicts[gi] = Some(RoomConflict::ConflictingPlayerIdentity);
                }
            }
        };
    // A single-key observation cannot add an identity edge. With no
    // declared roster anchors, a fully consistent strict index also proves
    // that no component needs quarantine; reuse that index rather than
    // building a second union-find graph. Any conflict uses the full path.
    let prevalidated = if room.players.is_empty() && conflicts.iter().all(Option::is_none) {
        IdentityIndex::create(&room, limits.max_players).ok()
    } else {
        None
    };
    if prevalidated.is_none()
        && room.games.iter().enumerate().any(|(i, g)| {
            conflicts[i].is_none()
                && (multiple_claims(&g.white, g.white_id.as_deref())
                    || multiple_claims(&g.black, g.black_id.as_deref()))
        })
    {
        quarantine_identity_conflicts(&room, &mut conflicts);
    }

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
    let identities = match prevalidated {
        Some(index) => index,
        None => IdentityIndex::create(&room, limits.max_players)?,
    };
    let kind = event_kind(&room, &identities);
    let stable_affiliations =
        (kind == EventKind::Team).then(|| StableTeamAffiliations::new(&room.players));
    let mut secondary_conflicts = 0;
    for (i, game) in kept_indices.iter().copied().zip(&room.games) {
        let a = identities.resolve_with_id(&game.white, game.white_id.as_deref());
        let b = identities.resolve_with_id(&game.black, game.black_id.as_deref());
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
    let (mut tables, _, _) = derive_parts_with_options(
        &room,
        limits,
        DeriveOptions {
            include_supplementary: false,
            include_pairings: true,
            include_identity_map: false,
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
        if excluded
            .iter()
            .any(|(_, _, reason)| *reason == RoomConflict::ConflictingPlayerIdentity)
        {
            warn(
                &mut tables.warnings,
                "conflicting_player_identity",
                "Conflicting player identity observations were quarantined without merging or fabricating identities.",
            );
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
