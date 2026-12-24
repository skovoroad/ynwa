use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::{
    FsTeamService, PlayerHandlers, PlayerSkillsUpdate, PlayerStaticAttributes, ServiceError,
    SkillBudgetRules, SkillCostEntry, TeamDetails, TeamPlayer, TeamService, TeamSummary,
    ALLOWED_SKILL_BUDGETS,
};

#[test]
fn list_teams_sorts_by_id_and_reads_display_name() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("zeta")).unwrap();
    fs::write(
        tmp.path().join("zeta/meta.toml"),
        "display_name = \"Zeta United\"\nskill_budget = 500",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("alpha")).unwrap();

    let service = FsTeamService::new(tmp.path());
    let teams = futures_list(&service).unwrap();

    assert_eq!(
        teams,
        vec![
            TeamSummary {
                team_id: "alpha".to_string(),
                display_name: "alpha".to_string(),
            },
            TeamSummary {
                team_id: "zeta".to_string(),
                display_name: "Zeta United".to_string(),
            },
        ]
    );
}

#[test]
fn list_teams_returns_empty_list_for_empty_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let service = FsTeamService::new(tmp.path());

    assert_eq!(futures_list(&service).unwrap(), vec![]);
}

#[test]
fn list_teams_reports_missing_directory_without_panicking() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("does-not-exist");
    let service = FsTeamService::new(&missing);

    let result = futures_list(&service);
    assert!(
        matches!(result, Err(ServiceError::Storage(_))),
        "expected Storage error, got {result:?}"
    );
}

fn futures_list(service: &FsTeamService) -> Result<Vec<TeamSummary>, ServiceError> {
    futures::executor::block_on(service.list_teams())
}

fn attributes(_number: u32) -> PlayerStaticAttributes {
    PlayerStaticAttributes {
        reaction_rate: 50,
        speed_rate: 50,
        tackle_rate: 50,
        shot_power: 50,
        shot_accuracy: 50,
    }
}

fn handlers_for(number: u32) -> PlayerHandlers {
    PlayerHandlers {
        i_have_ball: format!("handler i_have_ball player {number}"),
        ball_is_free: format!("handler ball_is_free player {number}"),
        team_has_ball: format!("handler team_has_ball player {number}"),
        opponent_has_ball: format!("handler opponent_has_ball player {number}"),
        i_have_set_piece: format!("handler i_have_set_piece player {number}"),
        team_has_set_piece: format!("handler team_has_set_piece player {number}"),
        opponent_has_set_piece: format!("handler opponent_has_set_piece player {number}"),
    }
}

fn play_positions(number: u32) -> HashMap<String, String> {
    HashMap::from([
        ("basic".to_string(), "A1".to_string()),
        ("attack".to_string(), format!("B{number}")),
        ("defence".to_string(), format!("C{number}")),
    ])
}

fn set_piece_positions(number: u32) -> HashMap<String, String> {
    HashMap::from([
        (
            "kick off own".to_string(),
            if number == 1 {
                "on_ball".to_string()
            } else {
                "A1".to_string()
            },
        ),
        ("goal kick own".to_string(), format!("K{number}")),
    ])
}

fn player(number: u32) -> TeamPlayer {
    TeamPlayer {
        number,
        name: format!("Player {number}"),
        static_attributes: attributes(number),
        play_positions: play_positions(number),
        set_piece_positions: set_piece_positions(number),
        handlers: handlers_for(number),
    }
}

fn team_details(team_id: &str) -> TeamDetails {
    TeamDetails {
        team_id: team_id.to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        preamble: "let aggression = 50".to_string(),
        players: (1..=11).map(player).collect(),
    }
}

const HANDLER_FILES: [&str; 7] = [
    "i_have_ball",
    "ball_is_free",
    "team_has_ball",
    "opponent_has_ball",
    "i_have_set_piece",
    "team_has_set_piece",
    "opponent_has_set_piece",
];

fn persist_team(dir: &Path, team_id: &str, team: &TeamDetails) {
    let team_dir = dir.join(team_id);
    let players_dir = team_dir.join("players");
    fs::create_dir_all(&players_dir).unwrap();
    let skill_budget = match team.skill_budget {
        Some(limit) => limit.to_string(),
        None => "\"unlimited\"".to_string(),
    };
    fs::write(
        team_dir.join("meta.toml"),
        format!(
            "display_name = {:?}\nskill_budget = {}\n",
            team.display_name, skill_budget
        ),
    )
    .unwrap();
    fs::write(team_dir.join("preamble.fs"), &team.preamble).unwrap();

    for player in &team.players {
        let player_dir = players_dir.join(format!("{:02}", player.number));
        fs::create_dir_all(&player_dir).unwrap();
        let attrs = &player.static_attributes;
        fs::write(
            player_dir.join("static.toml"),
            format!(
                "name = {:?}\nreaction_rate = {}\nspeed_rate = {}\ntackle_rate = {}\nshot_power = {}\nshot_accuracy = {}\n",
                player.name,
                attrs.reaction_rate,
                attrs.speed_rate,
                attrs.tackle_rate,
                attrs.shot_power,
                attrs.shot_accuracy,
            ),
        )
        .unwrap();
        let mut tactical = format!("number = {}\n", player.number);
        if !player.play_positions.is_empty() {
            tactical.push_str("\n[play_positions]\n");
            for (key, value) in &player.play_positions {
                tactical.push_str(&format!("{key:?} = {value:?}\n"));
            }
        }
        if !player.set_piece_positions.is_empty() {
            tactical.push_str("\n[set_piece_positions]\n");
            for (key, value) in &player.set_piece_positions {
                tactical.push_str(&format!("{key:?} = {value:?}\n"));
            }
        }
        fs::write(player_dir.join("tactical.toml"), tactical).unwrap();
        for (name, content) in [
            ("i_have_ball", &player.handlers.i_have_ball),
            ("ball_is_free", &player.handlers.ball_is_free),
            ("team_has_ball", &player.handlers.team_has_ball),
            ("opponent_has_ball", &player.handlers.opponent_has_ball),
            ("i_have_set_piece", &player.handlers.i_have_set_piece),
            ("team_has_set_piece", &player.handlers.team_has_set_piece),
            (
                "opponent_has_set_piece",
                &player.handlers.opponent_has_set_piece,
            ),
        ] {
            fs::write(player_dir.join(format!("{name}.fs")), content).unwrap();
        }
    }
}

fn get_team(service: &FsTeamService, team_id: &str) -> Result<TeamDetails, ServiceError> {
    futures::executor::block_on(service.get_team(team_id))
}

fn save_team(
    service: &FsTeamService,
    team_id: &str,
    team: TeamDetails,
) -> Result<(), ServiceError> {
    futures::executor::block_on(service.save_team(team_id, team))
}

fn save_team_skills(
    service: &FsTeamService,
    team_id: &str,
    players: Vec<PlayerSkillsUpdate>,
) -> Result<(), ServiceError> {
    futures::executor::block_on(service.save_team_skills(team_id, players))
}

fn get_skill_budget_rules(service: &FsTeamService) -> Result<SkillBudgetRules, ServiceError> {
    futures::executor::block_on(service.get_skill_budget_rules())
}

fn static_attributes(
    reaction_rate: u32,
    speed_rate: u32,
    tackle_rate: u32,
    shot_power: u32,
    shot_accuracy: u32,
) -> PlayerStaticAttributes {
    PlayerStaticAttributes {
        reaction_rate,
        speed_rate,
        tackle_rate,
        shot_power,
        shot_accuracy,
    }
}

fn all_skill_updates(team: &TeamDetails) -> Vec<PlayerSkillsUpdate> {
    team.players
        .iter()
        .map(|player| PlayerSkillsUpdate {
            number: player.number,
            static_attributes: player.static_attributes.clone(),
        })
        .collect()
}

#[test]
fn get_team_loads_full_team_with_and_without_meta() {
    for with_meta in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let mut expected = team_details("arsenal");
        persist_team(tmp.path(), "arsenal", &expected);
        if !with_meta {
            fs::remove_file(tmp.path().join("arsenal/meta.toml")).unwrap();
            expected.display_name = "arsenal".to_string();
            expected.skill_budget = None;
        }

        let service = FsTeamService::new(tmp.path());
        let loaded = get_team(&service, "arsenal").unwrap();

        assert_eq!(loaded, expected, "with_meta={with_meta}");
        let numbers: Vec<u32> = loaded.players.iter().map(|player| player.number).collect();
        assert_eq!(numbers, (1..=11).collect::<Vec<_>>());

        let handlers = &loaded.players[0].handlers;
        let unique: HashSet<&String> = [
            &handlers.i_have_ball,
            &handlers.ball_is_free,
            &handlers.team_has_ball,
            &handlers.opponent_has_ball,
            &handlers.i_have_set_piece,
            &handlers.team_has_set_piece,
            &handlers.opponent_has_set_piece,
        ]
        .into_iter()
        .collect();
        assert_eq!(unique.len(), 7, "all 7 handler slots must be distinct");
        assert_eq!(
            loaded.players[0]
                .set_piece_positions
                .get("kick off own")
                .map(String::as_str),
            Some("on_ball")
        );
        assert_eq!(
            loaded.players[0]
                .play_positions
                .get("attack")
                .map(String::as_str),
            Some("B1")
        );
    }
}

#[test]
fn team_service_accepts_hyphen_and_underscore_team_ids() {
    for team_id in ["team_a", "team-2", "Team A"] {
        let tmp = tempfile::tempdir().unwrap();
        let team = team_details(team_id);
        persist_team(tmp.path(), team_id, &team);
        let service = FsTeamService::new(tmp.path());

        let loaded = get_team(&service, team_id).unwrap();
        assert_eq!(loaded, team);
        save_team(&service, team_id, team.clone()).unwrap();
        assert_eq!(get_team(&service, team_id).unwrap(), team);
    }
}

#[test]
fn save_team_round_trips_edited_uncompilable_draft() {
    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    let service = FsTeamService::new(tmp.path());

    let mut edited = get_team(&service, "arsenal").unwrap();
    edited.display_name = "Edited FC".to_string();
    edited.preamble = "this is not valid footballscript !!!".to_string();
    edited.players[0].static_attributes = PlayerStaticAttributes {
        reaction_rate: 10,
        speed_rate: 10,
        tackle_rate: 10,
        shot_power: 10,
        shot_accuracy: 10,
    };
    edited.players[1].static_attributes = PlayerStaticAttributes {
        reaction_rate: 100,
        speed_rate: 100,
        tackle_rate: 100,
        shot_power: 100,
        shot_accuracy: 100,
    };
    edited.players[2]
        .play_positions
        .insert("attack".to_string(), "D4".to_string());
    edited.players[2]
        .set_piece_positions
        .insert("corner own left".to_string(), "on_ball".to_string());
    edited.players[4].name = String::new();
    edited.players[3].handlers = PlayerHandlers {
        i_have_ball: "not valid 0".to_string(),
        ball_is_free: "not valid 1".to_string(),
        team_has_ball: "not valid 2".to_string(),
        opponent_has_ball: "not valid 3".to_string(),
        i_have_set_piece: "not valid 4".to_string(),
        team_has_set_piece: "not valid 5".to_string(),
        opponent_has_set_piece: "not valid 6".to_string(),
    };
    edited.players.reverse();

    save_team(&service, "arsenal", edited.clone()).unwrap();

    let mut expected = edited;
    expected.players.sort_by_key(|player| player.number);
    let loaded = get_team(&service, "arsenal").unwrap();

    assert_eq!(loaded, expected);
    let numbers: Vec<u32> = loaded.players.iter().map(|player| player.number).collect();
    assert_eq!(numbers, (1..=11).collect::<Vec<_>>());
    assert_eq!(loaded.display_name, "Edited FC");
    assert_eq!(loaded.preamble, "this is not valid footballscript !!!");
    assert!(loaded.players[4].name.is_empty());
    assert_eq!(
        loaded.players[2]
            .set_piece_positions
            .get("corner own left")
            .map(String::as_str),
        Some("on_ball")
    );
    assert_eq!(
        loaded.players[2]
            .play_positions
            .get("attack")
            .map(String::as_str),
        Some("D4")
    );
    assert_eq!(loaded.players[3].handlers.i_have_set_piece, "not valid 4");
}

#[test]
fn get_team_rejects_invalid_team_ids() {
    for team_id in [
        "",
        " ",
        ".",
        "..",
        "../other",
        "a/b",
        "a\\b",
        "Arsenal!",
        "Команда",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let service = FsTeamService::new(tmp.path());

        match get_team(&service, team_id) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(
                    !message.is_empty(),
                    "team_id {team_id:?} message must be non-empty"
                );
            }
            other => panic!("team_id {team_id:?}: expected InvalidInput, got {other:?}"),
        }
    }
}

fn storage_error(service: &FsTeamService, team_id: &str) -> String {
    match get_team(service, team_id) {
        Err(ServiceError::Storage(message)) => message,
        other => panic!("expected Storage error, got {other:?}"),
    }
}

#[test]
fn get_team_reports_storage_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let service = FsTeamService::new(tmp.path());
    let message = storage_error(&service, "missing");
    assert!(
        message.contains("missing"),
        "missing team message must name the team: {message}"
    );
    assert!(
        message.contains("preamble.fs"),
        "missing team message must name the missing file: {message}"
    );

    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::remove_file(tmp.path().join("arsenal/preamble.fs")).unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(
        message.contains("preamble.fs"),
        "missing preamble message must name the file: {message}"
    );

    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::write(tmp.path().join("arsenal/meta.toml"), "not valid toml ][").unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(
        message.contains("meta.toml"),
        "corrupted meta message must name the file: {message}"
    );

    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::write(
        tmp.path().join("arsenal/players/01/static.toml"),
        "not valid toml ][",
    )
    .unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(
        message.contains("static.toml"),
        "corrupted static message must name the file: {message}"
    );

    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::write(
        tmp.path().join("arsenal/players/01/tactical.toml"),
        "not valid toml ][",
    )
    .unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(
        message.contains("tactical.toml"),
        "corrupted tactical message must name the file: {message}"
    );
}

#[test]
fn get_team_reports_missing_handler_files() {
    for name in HANDLER_FILES {
        let tmp = tempfile::tempdir().unwrap();
        persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
        fs::remove_file(tmp.path().join(format!("arsenal/players/01/{name}.fs"))).unwrap();

        let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
        let expected_file = format!("{name}.fs");
        assert!(
            message.contains(&expected_file),
            "message must name {expected_file}: {message}"
        );
    }
}

#[test]
fn save_team_rejects_invalid_request_payloads() {
    let valid = team_details("arsenal");
    let mut cases: Vec<(String, TeamDetails, String)> = Vec::new();

    for team_id in ["", " ", "../escape", "a/b", "Arsenal!", "Команда"] {
        cases.push((
            team_id.to_string(),
            valid.clone(),
            format!("team_id {team_id:?}"),
        ));
    }

    for count in [0usize, 10, 12] {
        let mut team = team_details("arsenal");
        team.players.resize(count, player(1));
        cases.push(("arsenal".to_string(), team, format!("roster size {count}")));
    }

    let mut duplicate = team_details("arsenal");
    duplicate.players[10].number = 10;
    cases.push((
        "arsenal".to_string(),
        duplicate,
        "duplicate player number".to_string(),
    ));

    for number in [0u32, 12] {
        let mut team = team_details("arsenal");
        team.players[0].number = number;
        cases.push((
            "arsenal".to_string(),
            team,
            format!("player number {number}"),
        ));
    }

    for rate in [9u32, 101] {
        for field in 0..5 {
            let mut team = team_details("arsenal");
            let attrs = &mut team.players[0].static_attributes;
            match field {
                0 => attrs.reaction_rate = rate,
                1 => attrs.speed_rate = rate,
                2 => attrs.tackle_rate = rate,
                3 => attrs.shot_power = rate,
                4 => attrs.shot_accuracy = rate,
                _ => unreachable!("five static attributes"),
            }
            cases.push((
                "arsenal".to_string(),
                team,
                format!("static attribute {field} = {rate}"),
            ));
        }
    }

    for (team_id, team, label) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let service = FsTeamService::new(tmp.path());

        match save_team(&service, &team_id, team) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(!message.is_empty(), "{label}: message must be non-empty");
            }
            other => panic!("{label}: expected InvalidInput, got {other:?}"),
        }
    }
}

#[test]
fn get_skill_budget_rules_returns_preset_budgets_and_service_owned_cost_table() {
    let tmp = tempfile::tempdir().unwrap();
    let service = FsTeamService::new(tmp.path());

    let rules = get_skill_budget_rules(&service).unwrap();
    let cost_table: &[SkillCostEntry] = &rules.cost_table;

    assert_eq!(
        ALLOWED_SKILL_BUDGETS,
        &[Some(300), Some(500), Some(750), Some(1000), None]
    );
    assert_eq!(rules.preset_budgets, ALLOWED_SKILL_BUDGETS.to_vec());
    assert_eq!(
        cost_table,
        [
            (10, 0, 0),
            (20, 1, 1),
            (30, 1, 2),
            (40, 1, 3),
            (50, 2, 5),
            (60, 2, 7),
            (70, 4, 11),
            (80, 4, 15),
            (90, 8, 23),
            (100, 8, 31),
        ]
        .map(|(value, step_cost, cumulative_cost)| SkillCostEntry {
            value,
            step_cost,
            cumulative_cost,
        })
    );
}

#[test]
fn save_team_skills_persists_only_static_attributes_within_budget() {
    let tmp = tempfile::tempdir().unwrap();
    let mut original = team_details("arsenal");
    original.skill_budget = Some(500);
    persist_team(tmp.path(), "arsenal", &original);
    let service = FsTeamService::new(tmp.path());

    let mut updates = all_skill_updates(&original);
    updates[0].static_attributes = static_attributes(60, 60, 60, 60, 60);
    updates[1].static_attributes = static_attributes(90, 50, 50, 50, 50);
    updates[8].static_attributes = static_attributes(50, 80, 50, 70, 50);
    save_team_skills(&service, "arsenal", updates.clone()).unwrap();

    let mut expected = original.clone();
    for update in &updates {
        let player = expected
            .players
            .iter_mut()
            .find(|player| player.number == update.number)
            .unwrap();
        player.static_attributes = update.static_attributes.clone();
    }
    let loaded = get_team(&service, "arsenal").unwrap();
    assert_eq!(loaded, expected);
    assert_eq!(loaded.skill_budget, Some(500));
    assert_eq!(loaded.preamble, original.preamble);
    for (loaded_player, original_player) in loaded.players.iter().zip(&original.players) {
        assert_eq!(loaded_player.name, original_player.name);
        assert_eq!(loaded_player.play_positions, original_player.play_positions);
        assert_eq!(
            loaded_player.set_piece_positions,
            original_player.set_piece_positions
        );
        assert_eq!(loaded_player.handlers, original_player.handlers);
    }
}

#[test]
fn save_team_skills_allows_any_valid_combination_for_unlimited_team() {
    let tmp = tempfile::tempdir().unwrap();
    let mut team = team_details("arsenal");
    team.skill_budget = None;
    persist_team(tmp.path(), "arsenal", &team);
    let service = FsTeamService::new(tmp.path());

    let maxed: Vec<PlayerSkillsUpdate> = team
        .players
        .iter()
        .map(|player| PlayerSkillsUpdate {
            number: player.number,
            static_attributes: static_attributes(100, 100, 100, 100, 100),
        })
        .collect();
    save_team_skills(&service, "arsenal", maxed).unwrap();

    let loaded = get_team(&service, "arsenal").unwrap();
    assert_eq!(loaded.skill_budget, None);
    for player in &loaded.players {
        assert_eq!(
            player.static_attributes,
            static_attributes(100, 100, 100, 100, 100)
        );
    }
}

#[test]
fn save_team_skills_rejects_invalid_requests_without_modifying_team() {
    let valid = team_details("arsenal");
    let base_updates = all_skill_updates(&valid);
    let mut cases: Vec<(String, String, Vec<PlayerSkillsUpdate>, String)> = Vec::new();

    for team_id in ["", " ", "../escape", "a/b", "Arsenal!", "Команда"] {
        cases.push((
            team_id.to_string(),
            "arsenal".to_string(),
            base_updates.clone(),
            format!("team_id {team_id:?}"),
        ));
    }

    for count in [0usize, 10, 12] {
        let players = (1..=11)
            .map(|number| PlayerSkillsUpdate {
                number,
                static_attributes: attributes(number),
            })
            .take(count)
            .chain((1..=11).map(|number| PlayerSkillsUpdate {
                number: number + 11,
                static_attributes: attributes(number),
            }))
            .take(count)
            .collect();
        cases.push((
            "arsenal".to_string(),
            "arsenal".to_string(),
            players,
            format!("roster size {count}"),
        ));
    }

    let mut duplicate = base_updates.clone();
    duplicate[10].number = 10;
    cases.push((
        "arsenal".to_string(),
        "arsenal".to_string(),
        duplicate,
        "duplicate player number".to_string(),
    ));

    for number in [0u32, 12] {
        let mut updates = base_updates.clone();
        updates[0].number = number;
        cases.push((
            "arsenal".to_string(),
            "arsenal".to_string(),
            updates,
            format!("player number {number}"),
        ));
    }

    for rate in [0u32, 9, 55, 101, 110] {
        for field in 0..5 {
            let mut updates = base_updates.clone();
            let attrs = &mut updates[0].static_attributes;
            match field {
                0 => attrs.reaction_rate = rate,
                1 => attrs.speed_rate = rate,
                2 => attrs.tackle_rate = rate,
                3 => attrs.shot_power = rate,
                4 => attrs.shot_accuracy = rate,
                _ => unreachable!("five static attributes"),
            }
            cases.push((
                "arsenal".to_string(),
                "arsenal".to_string(),
                updates,
                format!("static attribute {field} = {rate}"),
            ));
        }
    }

    let overflow: Vec<PlayerSkillsUpdate> = valid
        .players
        .iter()
        .map(|player| PlayerSkillsUpdate {
            number: player.number,
            static_attributes: static_attributes(100, 100, 100, 100, 100),
        })
        .collect();
    cases.push((
        "arsenal".to_string(),
        "arsenal".to_string(),
        overflow,
        "budget overflow".to_string(),
    ));

    for (request_team_id, persisted_team_id, updates, label) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let original = team_details(&persisted_team_id);
        persist_team(tmp.path(), &persisted_team_id, &original);
        let service = FsTeamService::new(tmp.path());

        match save_team_skills(&service, &request_team_id, updates) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(!message.is_empty(), "{label}: message must be non-empty");
            }
            other => panic!("{label}: expected InvalidInput, got {other:?}"),
        }
        assert_eq!(
            get_team(&service, &persisted_team_id).unwrap(),
            original,
            "{label}: rejected request must not modify the team"
        );
    }
}

#[test]
fn save_team_enforces_skill_budget_immutability() {
    let cases = [
        (Some(500u32), Some(300u32)),
        (Some(500), None),
        (None, Some(500)),
    ];

    for (persisted, attempted) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let mut original = team_details("arsenal");
        original.skill_budget = persisted;
        persist_team(tmp.path(), "arsenal", &original);
        let service = FsTeamService::new(tmp.path());

        let mut mutated = get_team(&service, "arsenal").unwrap();
        mutated.skill_budget = attempted;

        match save_team(&service, "arsenal", mutated) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(!message.is_empty());
            }
            other => panic!(
                "persisted {persisted:?} -> attempted {attempted:?}: expected InvalidInput, got {other:?}"
            ),
        }
        assert_eq!(get_team(&service, "arsenal").unwrap(), original);
    }
}

#[test]
fn save_team_validates_discrete_skills_and_team_budget() {
    let mut invalid_skill = team_details("arsenal");
    invalid_skill.players[0].static_attributes.speed_rate = 55;

    let mut over_budget = team_details("arsenal");
    for player in &mut over_budget.players {
        player.static_attributes = static_attributes(100, 100, 100, 100, 100);
    }

    for (label, team) in [
        ("non-multiple-of-10 skill", invalid_skill),
        ("budget overflow", over_budget),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
        let service = FsTeamService::new(tmp.path());

        match save_team(&service, "arsenal", team) {
            Err(ServiceError::InvalidInput(message)) => {
                assert!(!message.is_empty(), "{label}: message must be non-empty");
            }
            other => panic!("{label}: expected InvalidInput, got {other:?}"),
        }
    }
}
