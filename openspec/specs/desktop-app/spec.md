# desktop-app Specification

## Purpose

Defines the layered desktop application shell for YNWA, covering the async team and simulation service contracts, teams directory configuration, the initial Home screen, and the How-to-Play guide modal.

## Requirements

### Requirement: Async Team Service with Opaque Identifiers

The application service layer SHALL provide an asynchronous team listing contract that returns each team with an opaque identifier (`team_id`) and a separate display name (`display_name`), backed by filesystem storage in Stage 1 without exposing filesystem paths or requiring unique display names.

#### Scenario: Listing teams with opaque identifiers
- **WHEN** `list_teams` is invoked against a teams directory containing valid team directories (with or without `meta.toml`)
- **THEN** it returns a deterministic sorted list of team summaries where each entry carries an opaque `team_id` and its resolved `display_name`

#### Scenario: Handling missing or unreadable teams directory
- **WHEN** `list_teams` is invoked against a nonexistent or unreadable teams directory
- **THEN** it returns a structured error message without panicking

### Requirement: Async Batch Simulation Service Contract

The application service layer SHALL define an asynchronous batch simulation contract (`batch -> replay`) accepting team identifiers and match parameters and returning a match replay payload, so future local and remote implementations share the same boundary without coupling the client shell to engine internals.

#### Scenario: Simulation service contract exists without execution in shell stage
- **WHEN** the desktop application shell initializes its service state in Stage 1 item 1
- **THEN** the `SimulationService` trait and batch request/response types are compiled and wired into application state, while match execution is deferred to the match playback stage

### Requirement: Teams Directory Resolution

The desktop shell SHALL resolve the filesystem teams directory from the `YNWA_TEAMS_DIR` environment variable when set and non-empty, falling back to `./teams` otherwise.

#### Scenario: Resolving teams directory from environment or default
- **WHEN** the desktop shell resolves the teams directory with `YNWA_TEAMS_DIR` unset or empty
- **THEN** it selects `./teams`; when `YNWA_TEAMS_DIR` is set to a non-empty path, it selects that path

### Requirement: Home Screen Layout

The desktop frontend SHALL render the Home screen matching the visual design of `context/prototypes/index.html` (`Football::Code` header, pixel-art tactical pitch illustration, "Мои команды", "Матч", and "Как играть" buttons), without a team count badge and without prototype-only debug controls.

#### Scenario: Home screen displays prototype layout
- **WHEN** the desktop application opens the Home screen
- **THEN** the screen displays the `Football::Code` title, the pixel-art pitch illustration, and the three menu buttons ("Мои команды", "Матч", "Как играть")

#### Scenario: Primary navigation buttons perform no action in shell stage
- **WHEN** the user clicks "Мои команды" or "Матч" on the Home screen in Stage 1 item 1
- **THEN** no navigation, modal, or side effect occurs

### Requirement: How-to-Play Guide Modal

The Home screen SHALL open a 4-slide "Как играть" guide modal when the user clicks "Как играть", supporting slide navigation (previous/next buttons, indicator dots, `ArrowLeft`/`ArrowRight`) with boundary clamping and closing via close button, confirm button, `Escape`, or backdrop click.

#### Scenario: Opening and navigating the How-to-Play guide modal
- **WHEN** the user clicks "Как играть", navigates forward and backward across the 4 slides via buttons, indicator dots, or `ArrowLeft`/`ArrowRight` keys, and reopens the modal after closing it
- **THEN** the modal opens on slide 1 (`1 / 4`) with "Previous" disabled, updates the active slide and counter (`1 / 4` through `4 / 4`) with "Next" disabled on slide 4, and resets to slide 1 on subsequent opens

#### Scenario: Closing the How-to-Play guide modal
- **WHEN** the "Как играть" modal is open and the user clicks the close button, clicks the confirm button, clicks the modal backdrop, or presses `Escape`
- **THEN** the modal closes and returns focus to the Home screen
