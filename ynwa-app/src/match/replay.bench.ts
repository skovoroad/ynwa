import { describe, test } from 'vitest';
import type {
  MatchReplay,
  ReplayEvent,
  ReplayFrame,
  ReplayPlayer,
} from '../api/types';
import { advancePlayTime, sampleReplayAt } from './replay';

// Bind once so benchmark iterations do not pay module export getter overhead.
const sampleAt = sampleReplayAt;
const advance = advancePlayTime;

const DURATION_MS = 240_000;
const SAMPLE_RATE_HZ = 20;
const FRAME_INTERVAL_MS = 1000 / SAMPLE_RATE_HZ;
const FRAME_COUNT = Math.round(DURATION_MS / FRAME_INTERVAL_MS) + 1;
const PLAYER_COUNT = 22;

function buildReplayParts(): {
  header: MatchReplay['header'];
  frames: ReplayFrame[];
  events: ReplayEvent[];
} {
  const players: ReplayPlayer[] = Array.from(
    { length: PLAYER_COUNT },
    (_, index) => ({
      team_index: index < PLAYER_COUNT / 2 ? 0 : 1,
      number: (index % 11) + 1,
      name: `Player ${index + 1}`,
    }),
  );

  const frames: ReplayFrame[] = Array.from(
    { length: FRAME_COUNT },
    (_, frameIndex) => ({
      timestamp_ms: Math.round(frameIndex * FRAME_INTERVAL_MS),
      players: players.map((_, playerIndex) => {
        const phase = frameIndex * 0.04 + playerIndex * 0.7;
        return {
          x_cm: 3400 + Math.sin(phase) * 2800,
          z_cm: 5250 + Math.cos(phase * 0.7) * 4500,
        };
      }),
      ball: {
        x_cm: 3400 + Math.sin(frameIndex * 0.03) * 2000,
        y_cm: 0,
        z_cm: 5250 + Math.cos(frameIndex * 0.03) * 3000,
      },
      ball_owner: frameIndex % 100 === 0 ? 0 : null,
    }),
  );

  const events: ReplayEvent[] = [
    { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
    { kind: 'stage_change', timestamp_ms: 20_000, stage: 'play' },
  ];
  for (let second = 0; second <= DURATION_MS / 1000; second += 1) {
    events.push({
      kind: 'stats_snapshot',
      timestamp_ms: second * 1000,
      team_stats: [{ score: Math.floor(second / 60) }, { score: 0 }],
    });
  }

  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: SAMPLE_RATE_HZ,
      duration_ms: DURATION_MS,
      teams: [
        { team_id: 'home', display_name: 'Home' },
        { team_id: 'away', display_name: 'Away' },
      ],
      players,
      zones: [],
    },
    frames,
    events,
  };
}

const parts = buildReplayParts();
const warmReplay: MatchReplay = {
  header: parts.header,
  frames: parts.frames,
  events: parts.events,
};
const advanceReplay: MatchReplay = {
  header: parts.header,
  frames: parts.frames,
  events: parts.events,
};
let coldReplay: MatchReplay = {
  header: parts.header,
  frames: parts.frames,
  events: parts.events,
};

describe('4-minute replay playback', () => {
  test('sampleReplayAt with a cold motion cache', async ({ bench }) => {
    await bench(
      'sampleReplayAt (cold cache)',
      {
        beforeEach: () => {
          coldReplay = {
            header: parts.header,
            frames: parts.frames,
            events: parts.events,
          };
        },
      },
      () => {
        sampleAt(coldReplay, 123_456);
      },
    ).run();
  });

  test('sampleReplayAt with a warm motion cache', async ({ bench }) => {
    sampleAt(warmReplay, 123_456);
    await bench('sampleReplayAt (warm cache)', () => {
      sampleAt(warmReplay, 123_456);
    }).run();
  });

  test('advancePlayTime across stage boundaries', async ({ bench }) => {
    advance(advanceReplay, 0, 16);
    await bench('advancePlayTime', () => {
      advance(advanceReplay, 120_000, 16);
    }).run();
  });
});
