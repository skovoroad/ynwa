#[cfg(test)]
mod tests {
    use crate::FsTeamRepository;
    use std::fs;
    use ynwa_core::repository::TeamRepository;

    fn repo() -> FsTeamRepository {
        // Canonical test data lives in teams/ at the workspace root.
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("teams");
        FsTeamRepository::new(base)
    }

    // Grid notation: one or two uppercase letters followed by digits, e.g. "N3", "AA12".
    fn is_valid_grid_notation(s: &str) -> bool {
        let split = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
        let (letters, digits) = s.split_at(split);
        !letters.is_empty()
            && letters.chars().all(|c| c.is_ascii_alphabetic())
            && !digits.is_empty()
            && digits.chars().all(|c| c.is_ascii_digit())
    }

    #[test]
    fn loads_both_teams() {
        let repo = repo();
        for team_id in ["arsenal", "bournemouth"] {
            let team = repo.load_team(team_id).expect(team_id);
            assert!(!team.players.is_empty(), "{team_id}: no players");
            assert!(!team.preamble.is_empty(), "{team_id}: empty preamble");
        }
    }

    #[test]
    fn player_fields_are_valid() {
        let repo = repo();
        for team_id in ["arsenal", "bournemouth"] {
            let team = repo.load_team(team_id).expect(team_id);
            for p in &team.players {
                let s = &p.static_data;
                let t = &p.tactical;
                assert!(!s.name.is_empty(), "{team_id}: empty name");
                for (label, val) in [
                    ("reaction_rate", s.reaction_rate),
                    ("speed_rate", s.speed_rate),
                    ("tackle_rate", s.tackle_rate),
                    ("shot_power", s.shot_power),
                    ("shot_accuracy", s.shot_accuracy),
                ] {
                    assert!(
                        (10..=100).contains(&val),
                        "{team_id} #{}: {label}={val} out of 10-100",
                        t.number
                    );
                }
                assert!(
                    (1..=99).contains(&t.number),
                    "{team_id}: number {} out of range",
                    t.number
                );
                for (label, pos) in t.play_positions.iter().chain(t.set_piece_positions.iter()) {
                    if pos != "on_ball" {
                        assert!(
                            is_valid_grid_notation(pos),
                            "{team_id} #{}: {label}={pos:?} is not valid grid notation",
                            t.number
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn player_numbers_form_contiguous_sequence() {
        let repo = repo();
        for team_id in ["arsenal", "bournemouth"] {
            let team = repo.load_team(team_id).expect(team_id);
            let mut numbers: Vec<u32> = team.players.iter().map(|p| p.tactical.number).collect();
            numbers.sort();
            let expected: Vec<u32> = (1..=numbers.len() as u32).collect();
            assert_eq!(
                numbers, expected,
                "{team_id}: numbers must be 1..N with no gaps"
            );
        }
    }

    #[test]
    fn nonexistent_team_returns_error() {
        assert!(repo().load_team("team_x").is_err());
    }

    #[test]
    fn missing_players_dir_returns_error() {
        let tmp = tempfile::tempdir().unwrap();
        let team_dir = tmp.path().join("t");
        fs::create_dir_all(&team_dir).unwrap();
        fs::write(team_dir.join("preamble.lua"), "-- x").unwrap();
        // no players/ directory

        assert!(FsTeamRepository::new(tmp.path()).load_team("t").is_err());
    }

    #[test]
    fn empty_players_dir_returns_error() {
        let tmp = tempfile::tempdir().unwrap();
        let team_dir = tmp.path().join("t");
        fs::create_dir_all(team_dir.join("players")).unwrap();
        fs::write(team_dir.join("preamble.lua"), "-- empty").unwrap();

        assert!(FsTeamRepository::new(tmp.path()).load_team("t").is_err());
    }

    #[test]
    fn broken_static_toml_returns_error() {
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), "not valid toml ][").unwrap();
        fs::write(player_dir.join("tactical.toml"), tactical_toml_content()).unwrap();

        assert!(FsTeamRepository::new(tmp.path()).load_team("t").is_err());
    }

    #[test]
    fn missing_tactical_toml_returns_error() {
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        // no tactical.toml

        assert!(FsTeamRepository::new(tmp.path()).load_team("t").is_err());
    }

    #[test]
    fn missing_script_lua_returns_error() {
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        fs::write(player_dir.join("tactical.toml"), tactical_toml_content()).unwrap();

        let error = FsTeamRepository::new(tmp.path())
            .load_team("t")
            .err()
            .expect("missing script.lua must fail team loading");
        assert!(
            error.contains("script.lua"),
            "error should name the missing script.lua: {error}"
        );
    }

    #[test]
    fn present_script_lua_is_loaded() {
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        fs::write(player_dir.join("tactical.toml"), tactical_toml_content()).unwrap();
        fs::write(player_dir.join("script.lua"), "function i_have_ball() end").unwrap();

        let team = FsTeamRepository::new(tmp.path()).load_team("t").unwrap();
        assert_eq!(team.players[0].script, "function i_have_ball() end");
    }

    // Player order is deterministic (sorted by directory name) because global player
    // indices in ynwa-core depend on position in the players array.
    #[test]
    fn players_are_sorted_by_directory_name() {
        let tmp = tempfile::tempdir().unwrap();
        // Directories created in reverse order; loaded order must follow directory name sort.
        for (dir, number) in [("03", 3u32), ("01", 1), ("02", 2)] {
            let player_dir = tmp.path().join(format!("t/players/{dir}"));
            fs::create_dir_all(&player_dir).unwrap();
            let tactical = format!(
                "number = {number}\n\n[play_positions]\nattack = \"A1\"\ndefence = \"A1\"\n\n[set_piece_positions]\n\"kick off\" = \"A1\""
            );
            fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
            fs::write(player_dir.join("tactical.toml"), tactical).unwrap();
            fs::write(player_dir.join("script.lua"), "-- x").unwrap();
        }
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();

        let team = FsTeamRepository::new(tmp.path()).load_team("t").unwrap();
        let numbers: Vec<u32> = team.players.iter().map(|p| p.tactical.number).collect();
        assert_eq!(numbers, vec![1, 2, 3]);
    }

    fn static_toml_content() -> &'static str {
        "name = \"Test Player\"\nreaction_rate = 50\nspeed_rate = 50\ntackle_rate = 50\nshot_power = 50\nshot_accuracy = 50"
    }

    fn tactical_toml_content() -> &'static str {
        "number = 1\n\n[play_positions]\nattack = \"A1\"\ndefence = \"A1\"\n\n[set_piece_positions]\n\"kick off\" = \"A1\""
    }

    #[test]
    fn set_piece_positions_default_to_empty() {
        // tactical.toml without [set_piece_positions] section parses without error.
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        fs::write(player_dir.join("tactical.toml"), "number = 1").unwrap();
        fs::write(player_dir.join("script.lua"), "-- x").unwrap();

        let team = FsTeamRepository::new(tmp.path()).load_team("t").unwrap();
        assert!(team.players[0].tactical.set_piece_positions.is_empty());
    }

    #[test]
    fn set_piece_positions_parsed_when_present() {
        let tmp = tempfile::tempdir().unwrap();
        let player_dir = tmp.path().join("t/players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(tmp.path().join("t/preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        let tactical = r#"
number = 1

[play_positions]
attack = "A1"
defence = "A1"

[set_piece_positions]
"goal kick own" = "B2"
"goal kick opp" = "C3"
"corner own left" = "D4"
"#;
        fs::write(player_dir.join("tactical.toml"), tactical).unwrap();
        fs::write(player_dir.join("script.lua"), "-- x").unwrap();

        let team = FsTeamRepository::new(tmp.path()).load_team("t").unwrap();
        let spp = &team.players[0].tactical.set_piece_positions;
        assert_eq!(spp.get("goal kick own").map(String::as_str), Some("B2"));
        assert_eq!(spp.get("goal kick opp").map(String::as_str), Some("C3"));
        assert_eq!(spp.get("corner own left").map(String::as_str), Some("D4"));
        assert!(!spp.contains_key("corner own right"));
    }

    fn minimal_team_dir(root: &std::path::Path, team_id: &str) -> std::path::PathBuf {
        let team_dir = root.join(team_id);
        let player_dir = team_dir.join("players/01");
        fs::create_dir_all(&player_dir).unwrap();
        fs::write(team_dir.join("preamble.lua"), "-- x").unwrap();
        fs::write(player_dir.join("static.toml"), static_toml_content()).unwrap();
        fs::write(player_dir.join("tactical.toml"), tactical_toml_content()).unwrap();
        fs::write(player_dir.join("script.lua"), "-- x").unwrap();
        team_dir
    }

    #[test]
    fn meta_toml_provides_display_name() {
        let tmp = tempfile::tempdir().unwrap();
        let team_dir = minimal_team_dir(tmp.path(), "t");
        fs::write(team_dir.join("meta.toml"), "display_name = \"Custom Team\"").unwrap();

        let team = FsTeamRepository::new(tmp.path()).load_team("t").unwrap();
        assert_eq!(team.display_name, "Custom Team");
    }

    #[test]
    fn missing_meta_toml_falls_back_to_team_id() {
        let tmp = tempfile::tempdir().unwrap();
        minimal_team_dir(tmp.path(), "custom_id");

        let team = FsTeamRepository::new(tmp.path())
            .load_team("custom_id")
            .unwrap();
        assert_eq!(team.display_name, "custom_id");
    }
}
