-- Spy script for testing the dispatch mechanism.
-- Defines all reaction handlers to return tagged decisions so tests can verify
-- which handler was invoked through the `reason` field.

function i_have_ball() return stop("spy:i_have_ball") end
function ball_is_free() return stop("spy:ball_is_free") end
function team_has_ball() return stop("spy:team_has_ball") end
function opponent_has_ball() return stop("spy:opponent_has_ball") end
function team_has_set_piece() return stop("spy:team_has_set_piece") end
function opponent_has_set_piece() return stop("spy:opponent_has_set_piece") end
function i_have_set_piece() return stop("spy:i_have_set_piece") end
