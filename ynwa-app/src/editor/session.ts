import type { HandlerId, Task, TeamDetails, TeamPlayer } from '../api/types';

export interface EditorPaneContext {
  team: TeamDetails;
  selectedPlayerNumber: number;
  onSelectPlayer: (playerNumber: number) => void;
  onPositionsPreview: (team: TeamDetails) => void;
  onPositionsCommit: (team: TeamDetails) => void;
  onTaskChange: (
    playerNumber: number,
    handlerId: HandlerId,
    task: Task,
  ) => void;
}

function cloneTask(task: Task): Task {
  return task.kind === 'template'
    ? { ...task, params: { ...task.params } }
    : { ...task };
}

function clonePlayer(player: TeamPlayer): TeamPlayer {
  return {
    number: player.number,
    name: player.name,
    static_attributes: { ...player.static_attributes },
    play_positions: { ...player.play_positions },
    set_piece_positions: { ...player.set_piece_positions },
    tasks: {
      i_have_ball: cloneTask(player.tasks.i_have_ball),
      ball_is_free: cloneTask(player.tasks.ball_is_free),
      team_has_ball: cloneTask(player.tasks.team_has_ball),
      opponent_has_ball: cloneTask(player.tasks.opponent_has_ball),
      i_have_set_piece: cloneTask(player.tasks.i_have_set_piece),
      team_has_set_piece: cloneTask(player.tasks.team_has_set_piece),
      opponent_has_set_piece: cloneTask(player.tasks.opponent_has_set_piece),
    },
  };
}

export function cloneTeam(team: TeamDetails): TeamDetails {
  return {
    team_id: team.team_id,
    display_name: team.display_name,
    skill_budget: team.skill_budget,
    players: team.players.map(clonePlayer),
  };
}
