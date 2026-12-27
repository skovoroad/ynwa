# Игровые

## Отбор или атака

**Описание**:

    Если ты среди {let press_count = 3} ближайших к мячу - отбирай мяч. В противном случае беги в атакующую позицию.

**Код**:

    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to attack_position

## Отбор или оборона

**Описание**:

    Если ты среди {let press_count = 3} ближайших к мячу - отбирай мяч. В противном случае беги в обороняющуюся позицию.

**Код**:

    if is_among_closest_to_ball(count = press_count) then
        decision: chase_ball
    end if
    decision: run_to defence_position

## Отбор в заданном радиусе или оборона

**Описание**:

    Если мяч ближе {let press_distance = 15} метров - отбирай мяч. В противном случае беги в оборонуяющуюся позицию.

**Код**:

    if distance(from = my_position, to = ball_position) < press_distance then
        decision: chase_ball
    end if
    decision: run_to defence_position

## Пасуй ближнему из списка

**Описание**:

    Пасуй ближнему из списка {let targets = teammates[...]}.

**Код**:

    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for

## Пасуй первому свободному из списка

**Описание**:

    Пасуй первому свободному из списка {let targets = teammates[...]}.
    Если свободных нет - пасуй ближайшему.

**Код**:

    for p in targets
    where
        is_free(player = p)
    do
        decision: pass_to p
    end for

    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for

## Пасуй свободному из списка, если он перед тобой, или беги в атаку

**Описание**:

    Пасуй ближнему свободному из списка {let targets = teammates[...]}, если он ближе тебя к чужим воротам.
    Если свободных перед собой нет - беги в атакущую позицию.

**Код**:

    for p in targets
    order by distance_to_me asc
    where
        is_free(player = p) and is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    decision: run_to attack_position

## Пасуй свободному из списка, если он перед тобой, или беги в штрафную и бей

**Описание**:

    Пасуй первому свободному из списка {let targets = teammates[9, 10, 7, 11]}, если он ближе тебя к чужим воротам.
    Если свободных перед собой нет - беги в чужую штрафную и бей.

**Код**:

    for p in targets
    where
        is_free(player = p) and is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for

    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if

    decision: run_to opponent_penalty_area

## Беги к воротам и бей

**Описание**:

    Беги в зону {let shooting_zone = region I27:R40} и бей по воротам.

**Код**:

    if my_position in shooting_zone then
        decision: shoot_to_goal
    end if
    decision: run_to shooting_zone

## Беги в чужую штрафную и бей

**Описание**:

    Беги в чужую штрафную и бей по воротам.

**Код**:

    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area

## Стандартное поведение голкипера с мячом

**Описание**:

    Если в радиусе 15 метров есть игрок - отдай пас ему, иначе выбей в поле.

**Код**:

    decision: default_goalkeeper_with_ball

## Перемещения голкипера без мяча

**Описание**:

    Оставайся в оборонительной позиции, смещайся, чтобы стоять напротив мяча.

**Код**:

    decision: default_goalkeeper_cover_position

## Стандартная игра голкипера без мяча

**Описание**:

    Если мяч ближе {let catch_distance = 10} метров - лови.
    Смещайся в {let left_zone = region M1:M2}, если мяч на левой половине поля.
    Смещайся в {let right_zone = region N1:N2}, если мяч на правой половине поля.

**Код**:

    if distance(from = my_position, to = ball_position) < catch_distance then
        decision: chase_ball because "goalkeeper's jump"
    end if

    if ball_position in left_half then
        decision: run_to left_zone because "left side"
    end if

    if ball_position in right_half then
        decision: run_to right_zone because "right side"
    end if

    decision: default_goalkeeper_cover_position

## Беги в оборону

**Описание**:

    Беги в заданную оборонительную позицию.

**Код**:

    decision: run_to defence_position

## Беги в атаку

**Описание**:

    Беги в заданную атакующую позицию.

**Код**:

    decision: run_to attack_position

## Пас форварду вперёд, или беги в штрафную и бей сам

**Описание**:

    Пасуй нападающему из списка {let players = teammates[10, 11]}, если он впереди тебя.
    Если нападающего впереди нет, беги в чужую штрафную и там бей по воротам сам.

**Код**:

    for p in players
    where
        is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    if my_position in opponent_penalty_area then
        decision: shoot_to_goal
    end if
    decision: run_to opponent_penalty_area

## Если мяч впереди тебя, беги в атаку, если позади - беги в оборону

**Описание**:

    Если мяч впереди тебя - беги в атакущую позицию.
    Если мяч позади тебя - беги в оборонительную позицию.
    Если ты ближний к мячу - подбери его.

**Код**:

    if is_among_closest_to_ball(count = 1) then
        decision: chase_ball
    end if
    if is_behind(pos = ball, of = my_position) then
        decision: run_to defence_position
    end if
    decision: run_to attack_position

## Подключение в атаку или возврат в оборону по положению мяча

**Описание**:

    Если мяч позади тебя - беги в оборону, иначе беги в атакущую позицию.

**Код**:

    if is_behind(pos = ball, of = my_position) then
        decision: run_to defence_position
    end if
    decision: run_to attack_position

## Отбор мяча в опорной зоне

**Описание**:

    Если мяч в зоне {let target_region = region E8:V20} или ближе {let press_distance = 15} метров - отбирай его.
    Иначе беги в оборонительную позицию.

**Код**:

    if ball_position in target_region then
        decision: chase_ball
    end if
    if distance(from = my_position, to = ball_position) < press_distance then
        decision: chase_ball
    end if
    decision: run_to defence_position

## Прорыв в зону и пас свободному или ближнему

**Описание**:

    Беги с мячом в зону {let target_zone = region C30:G40}. Оказавшись в ней, пасуй первому свободному из {let targets = teammates[9, 10, 7, 11]}, а если свободных нет - ближайшему из них.

**Код**:

    if my_position in target_zone then
        for p in targets
        where
            is_free(player = p)
        do
            decision: pass_to p
        end for
        for p in targets
        order by distance_to_me asc
        do
            decision: pass_to p
        end for
    end if
    decision: run_to target_zone

## Пасуй ближнему вперёд из списка, иначе просто ближнему

**Описание**:

    Пасуй ближайшему игроку из {let targets = teammates[6, 7, 8]}, который находится впереди тебя. Если впереди никого нет - пасуй ближайшему из списка.

**Код**:

    for p in targets
    order by distance_to_me asc
    where
        is_ahead(pos = p, of = my_position)
    do
        decision: pass_to p
    end for
    for p in targets
    order by distance_to_me asc
    do
        decision: pass_to p
    end for

## Беги в зону удара и бей, под прессингом пасуй свободному

**Описание**:

    Если ты в зоне {let shooting_zone = region I32:R40} - бей по воротам. Если в радиусе {let pressure_radius = 5} метров есть соперник - пасуй свободному из {let targets = teammates[9, 10, 11]}. Иначе беги в {shooting_zone}.

**Код**:

    if my_position in shooting_zone then
        decision: shoot_to_goal
    end if
    if count_opponents_around(pos = my_position, radius = pressure_radius) > 0 then
        for p in targets
        where
            is_free(player = p)
        do
            decision: pass_to p
        end for
    end if
    decision: run_to shooting_zone

# Стандартные положения

## Стандартный розыгрыш

**Описание**:

    Выполни стандартный розыгрыш мяча.

**Код**:

    decision: default_set_piece_kick

## Исполнить стандарт, если ближе всех, иначе базовая позиция

**Описание**:

    Если ты ближе всех к мячу - беги к мячу для розыгрыша, иначе займи базовую позицию.

**Код**:

    if is_among_closest_to_ball(count = 1) then
        decision: run_to ball_position because "take set piece"
    end if
    decision: run_to basic_position because "set-piece shape"

## Занять базовую позицию

**Описание**:

    Займи заданную базовую позицию.

**Код**:

    decision: run_to basic_position
