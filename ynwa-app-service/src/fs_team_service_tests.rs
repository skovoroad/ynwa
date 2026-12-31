use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use crate::{
    FsTeamService, PlayerStaticAttributes, PlayerTasks, ServiceError, SkillBudgetRules,
    SkillCostEntry, Task, TeamDetails, TeamPlayer, TeamService, TeamSummary, ALLOWED_SKILL_BUDGETS,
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

fn inline(code: impl Into<String>) -> Task {
    Task::InlineCode { code: code.into() }
}

fn tasks_for(number: u32) -> PlayerTasks {
    PlayerTasks {
        i_have_ball: inline(format!("handler i_have_ball player {number}")),
        ball_is_free: inline(format!("handler ball_is_free player {number}")),
        team_has_ball: inline(format!("handler team_has_ball player {number}")),
        opponent_has_ball: inline(format!("handler opponent_has_ball player {number}")),
        i_have_set_piece: inline(format!("handler i_have_set_piece player {number}")),
        team_has_set_piece: inline(format!("handler team_has_set_piece player {number}")),
        opponent_has_set_piece: inline(format!("handler opponent_has_set_piece player {number}")),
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
        tasks: tasks_for(number),
    }
}

fn team_details(team_id: &str) -> TeamDetails {
    TeamDetails {
        team_id: team_id.to_string(),
        display_name: "Arsenal".to_string(),
        skill_budget: Some(500),
        players: (1..=11).map(player).collect(),
    }
}

const TASK_SECTIONS: [&str; 7] = [
    "i_have_ball",
    "ball_is_free",
    "team_has_ball",
    "opponent_has_ball",
    "i_have_set_piece",
    "team_has_set_piece",
    "opponent_has_set_piece",
];

fn task_toml(section: &str, task: &Task) -> String {
    match task {
        Task::InlineCode { code } => {
            format!("[{section}]\nkind = \"code\"\ncode = '''{code}'''")
        }
        Task::Templated {
            template_id,
            params,
        } => {
            let mut out = format!("[{section}]\nkind = \"template\"\ntemplate = \"{template_id}\"");
            if !params.is_empty() {
                out.push_str(&format!("\n\n[{section}.params]"));
                for (key, value) in params {
                    out.push_str(&format!("\n{key} = \"{value}\""));
                }
            }
            out
        }
    }
}

fn player_tasks_toml(tasks: &PlayerTasks) -> String {
    [
        ("i_have_ball", &tasks.i_have_ball),
        ("ball_is_free", &tasks.ball_is_free),
        ("team_has_ball", &tasks.team_has_ball),
        ("opponent_has_ball", &tasks.opponent_has_ball),
        ("i_have_set_piece", &tasks.i_have_set_piece),
        ("team_has_set_piece", &tasks.team_has_set_piece),
        ("opponent_has_set_piece", &tasks.opponent_has_set_piece),
    ]
    .into_iter()
    .map(|(section, task)| task_toml(section, task))
    .collect::<Vec<_>>()
    .join("\n\n")
        + "\n"
}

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
        fs::write(
            player_dir.join("tasks.toml"),
            player_tasks_toml(&player.tasks),
        )
        .unwrap();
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

        let tasks = &loaded.players[0].tasks;
        let slots = [
            &tasks.i_have_ball,
            &tasks.ball_is_free,
            &tasks.team_has_ball,
            &tasks.opponent_has_ball,
            &tasks.i_have_set_piece,
            &tasks.team_has_set_piece,
            &tasks.opponent_has_set_piece,
        ];
        for (index, slot) in slots.iter().enumerate() {
            assert!(
                !slots[index + 1..].contains(slot),
                "all 7 task slots must be distinct"
            );
        }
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
    edited.players[3].tasks = PlayerTasks {
        i_have_ball: inline("not valid 0"),
        ball_is_free: Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        },
        team_has_ball: inline("not valid 2"),
        opponent_has_ball: inline("not valid 3"),
        i_have_set_piece: inline("not valid 4"),
        team_has_set_piece: inline("not valid 5"),
        opponent_has_set_piece: inline("not valid 6"),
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
    assert_eq!(
        loaded.players[3].tasks.i_have_set_piece,
        inline("not valid 4")
    );
    assert_eq!(
        loaded.players[3].tasks.ball_is_free,
        Task::Templated {
            template_id: "press_or_attack".to_string(),
            params: BTreeMap::from([("press_count".to_string(), "5".to_string())]),
        }
    );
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
fn get_team_reports_missing_tasks_toml_and_sections() {
    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::remove_file(tmp.path().join("arsenal/players/01/tasks.toml")).unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(
        message.contains("tasks.toml"),
        "message must name tasks.toml: {message}"
    );

    for missing in TASK_SECTIONS {
        let tmp = tempfile::tempdir().unwrap();
        persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
        let content = TASK_SECTIONS
            .iter()
            .filter(|section| **section != missing)
            .map(|section| format!("[{section}]\nkind = \"code\"\ncode = \"decision: stop\""))
            .collect::<Vec<_>>()
            .join("\n\n");
        fs::write(
            tmp.path().join("arsenal/players/01/tasks.toml"),
            content + "\n",
        )
        .unwrap();

        let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
        assert!(
            message.contains("tasks.toml") && message.contains(missing),
            "message must name tasks.toml and {missing}: {message}"
        );
    }
}

#[test]
fn get_team_rejects_over_budget_and_non_step_10_teams_on_disk_as_storage_errors() {
    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    fs::write(
        tmp.path().join("arsenal/meta.toml"),
        "display_name = \"Arsenal\"\nskill_budget = 200\n",
    )
    .unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(!message.is_empty());

    let tmp = tempfile::tempdir().unwrap();
    persist_team(tmp.path(), "arsenal", &team_details("arsenal"));
    let static_path = tmp.path().join("arsenal/players/01/static.toml");
    let original = fs::read_to_string(&static_path).unwrap();
    fs::write(
        &static_path,
        original.replace("reaction_rate = 50", "reaction_rate = 55"),
    )
    .unwrap();
    let message = storage_error(&FsTeamService::new(tmp.path()), "arsenal");
    assert!(!message.is_empty());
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
fn save_team_persists_updated_skills_within_budget_and_preserves_tactic_and_code() {
    let tmp = tempfile::tempdir().unwrap();
    let mut original = team_details("arsenal");
    original.skill_budget = Some(500);
    persist_team(tmp.path(), "arsenal", &original);
    let service = FsTeamService::new(tmp.path());

    let mut edited = get_team(&service, "arsenal").unwrap();
    edited.players[0].static_attributes = static_attributes(60, 60, 60, 60, 60);
    edited.players[1].static_attributes = static_attributes(90, 50, 50, 50, 50);
    edited.players[8].static_attributes = static_attributes(50, 80, 50, 70, 50);
    save_team(&service, "arsenal", edited.clone()).unwrap();

    let loaded = get_team(&service, "arsenal").unwrap();
    assert_eq!(loaded, edited);
    assert_eq!(loaded.skill_budget, Some(500));
    for (loaded_player, original_player) in loaded.players.iter().zip(&original.players) {
        assert_eq!(loaded_player.name, original_player.name);
        assert_eq!(loaded_player.play_positions, original_player.play_positions);
        assert_eq!(
            loaded_player.set_piece_positions,
            original_player.set_piece_positions
        );
        assert_eq!(loaded_player.tasks, original_player.tasks);
    }
}

#[test]
fn save_team_allows_any_valid_skill_combination_for_unlimited_team() {
    let tmp = tempfile::tempdir().unwrap();
    let mut team = team_details("arsenal");
    team.skill_budget = None;
    persist_team(tmp.path(), "arsenal", &team);
    let service = FsTeamService::new(tmp.path());

    let mut maxed = get_team(&service, "arsenal").unwrap();
    for player in &mut maxed.players {
        player.static_attributes = static_attributes(100, 100, 100, 100, 100);
    }
    save_team(&service, "arsenal", maxed).unwrap();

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
