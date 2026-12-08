/* Shared match kinematics and pixel-art entity sprites (used by both 2D and 3D renderers) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS } = App.Config;
  const { clamp } = App.Model;

  // Compute normalized (u, v) in [0..1] for the ball and all 22 players at time t
  function computeEntities(matchState, t) {
    const bu = 0.5 + 0.36 * Math.sin(t * 0.55) * Math.cos(t * 0.21);
    const bv = 0.5 + 0.32 * Math.sin(t * 0.78);
    const bvu = 0.36 * (
      0.55 * Math.cos(t * 0.55) * Math.cos(t * 0.21) -
      0.21 * Math.sin(t * 0.55) * Math.sin(t * 0.21)
    );

    const players = [];

    matchState.playersA.forEach((p) => {
      const baseU = (p.base.r - 0.5) / GRID_ROWS;
      const baseV = (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.sin(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.sin(t * 1.1) * (0.7 / GRID_COLS) : Math.cos(t * 0.7 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? 1 : (0.9 * Math.cos(t * 0.9 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#eab308' : matchState.teamA.color,
        num: p.num,
        phaseOffset: p.num % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    matchState.playersB.forEach((p) => {
      const baseU = 1 - (p.base.r - 0.5) / GRID_ROWS;
      const baseV = 1 - (p.base.c - 0.5) / GRID_COLS;
      const du = p.num === 1 ? 0 : Math.cos(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + (bu - 0.5) * 0.18;
      const dv = p.num === 1 ? Math.cos(t * 1.1) * (0.7 / GRID_COLS) : Math.sin(t * 0.75 + p.num) * (0.9 / GRID_COLS);
      const vu = p.num === 1 ? -1 : (-0.85 * Math.sin(t * 0.85 + p.num) * (1.1 / GRID_ROWS) + bvu * 0.18);
      players.push({
        u: clamp(baseU + du, 0.02, 0.98),
        v: clamp(baseV + dv, 0.04, 0.96),
        shirtColor: p.num === 1 ? '#10b981' : matchState.teamB.color,
        num: p.num,
        phaseOffset: (p.num + 1) % 2,
        dir: vu >= 0 ? 1 : -1,
      });
    });

    return { ball: { u: bu, v: bv }, players };
  }

  function drawPixelRunner(ctx, cx, cy, shirtColor, num, phaseOffset, dir, px, strideFrame, monoFont) {
    const ix = Math.round(cx);
    const iy = Math.round(cy);
    const step = (strideFrame + phaseOffset) % 2;
    const d = dir >= 0 ? 1 : -1;
    const pFont = Math.max(8, Math.min(11, Math.round(px * 4.2)));

    function pRect(lx, ly, lw, lh, color) {
      ctx.fillStyle = color;
      const rx = d === 1 ? ix + lx * px : ix - (lx + lw) * px;
      ctx.fillRect(Math.round(rx), Math.round(iy + ly * px), Math.round(lw * px), Math.round(lh * px));
    }

    // Ground shadow
    ctx.beginPath();
    ctx.ellipse(ix, Math.round(iy + px * 4.4), px * 2.1, px * 0.65, 0, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(6, 16, 34, 0.24)';
    ctx.fill();

    // Back leg
    if (step === 0) {
      pRect(-2.2, 2.1, 1.3, 2.0, '#d8a466');
      pRect(-2.4, 3.6, 1.6, 0.8, '#0f172a');
    } else {
      pRect(-0.6, 2.3, 1.3, 1.9, '#d8a466');
      pRect(-0.6, 3.7, 1.6, 0.8, '#0f172a');
    }

    // Torso & shorts
    pRect(-1.7, -2.0, 3.6, 3.5, '#061022');
    pRect(-1.3, -1.6, 2.8, 2.8, shirtColor);
    pRect(-1.5, 1.2, 3.0, 1.4, '#0f172a');

    // Front leg
    if (step === 0) {
      pRect(0.9, 2.2, 1.3, 1.9, '#f1c27d');
      pRect(1.0, 3.6, 1.8, 0.8, '#0f172a');
    } else {
      pRect(-1.6, 2.1, 1.3, 2.0, '#f1c27d');
      pRect(-1.4, 3.6, 1.7, 0.8, '#0f172a');
    }

    // Head
    pRect(-0.8, -4.8, 2.8, 2.8, '#061022');
    pRect(-0.4, -4.4, 2.0, 2.0, '#f1c27d');
    pRect(-0.6, -4.6, 1.8, 0.9, '#1e293b');
    pRect(-0.6, -3.9, 0.7, 1.1, '#1e293b');

    // Sleeve & forearm
    pRect(step === 0 ? 0.4 : -0.4, -1.0, 1.2, 1.2, shirtColor);
    pRect(step === 0 ? 1.1 : -0.7, -0.2, 1.0, 1.2, '#f1c27d');

    // Player number superscript
    const numX = Math.round(ix + px * 2.8);
    const numY = Math.round(iy - px * 4.8);
    ctx.font = `700 ${pFont}px ${monoFont}`;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.lineWidth = 2.2;
    ctx.lineJoin = 'round';
    ctx.strokeStyle = 'rgba(6, 16, 34, 0.9)';
    ctx.strokeText(String(num), numX, numY);
    ctx.fillStyle = 'rgba(248, 250, 252, 0.94)';
    ctx.fillText(String(num), numX, numY);
  }

  function drawPixelBall(ctx, bx, by, bR, t) {
    const bix = Math.round(bx);
    const biy = Math.round(by);

    ctx.beginPath();
    ctx.ellipse(bix + 1, biy + bR * 0.85, bR * 0.95, bR * 0.45, 0, 0, Math.PI * 2);
    ctx.fillStyle = 'rgba(6, 16, 34, 0.42)';
    ctx.fill();

    ctx.beginPath();
    ctx.arc(bix, biy, bR, 0, Math.PI * 2);
    ctx.fillStyle = '#ffffff';
    ctx.fill();
    ctx.lineWidth = 1.2;
    ctx.strokeStyle = '#061022';
    ctx.stroke();

    const spin = t * 5;
    ctx.fillStyle = '#0f172a';
    ctx.fillRect(Math.round(bix + Math.cos(spin) * bR * 0.35 - 1), Math.round(biy + Math.sin(spin) * bR * 0.35 - 1), 2, 2);
    ctx.fillRect(Math.round(bix - Math.cos(spin) * bR * 0.45 - 1), Math.round(biy - Math.sin(spin) * bR * 0.35 - 1), 2, 2);
  }

  App.MatchSprites = {
    computeEntities,
    drawPixelRunner,
    drawPixelBall,
  };
})(window.YNWA = window.YNWA || {});

