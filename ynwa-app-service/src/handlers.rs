use ynwa_fs_compiler::codegen::HandlerKind;
use ynwa_fs_compiler::team::PlayerSource;

use crate::contracts::PlayerHandlers;

pub(crate) fn player_source_from_handlers(number: u32, handlers: &PlayerHandlers) -> PlayerSource {
    PlayerSource::new(number, |kind| match kind {
        HandlerKind::IHaveBall => handlers.i_have_ball.clone(),
        HandlerKind::BallIsFree => handlers.ball_is_free.clone(),
        HandlerKind::TeamHasBall => handlers.team_has_ball.clone(),
        HandlerKind::OpponentHasBall => handlers.opponent_has_ball.clone(),
        HandlerKind::IHaveSetPiece => handlers.i_have_set_piece.clone(),
        HandlerKind::TeamHasSetPiece => handlers.team_has_set_piece.clone(),
        HandlerKind::OpponentHasSetPiece => handlers.opponent_has_set_piece.clone(),
    })
}
