/* Match 2D Tactical Pitch Renderer (horizontal 40x26 grid with pixel-art runners) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS } = App.Config;
  const { colToLetter } = App.Model;
  const { getMonoFont } = App.UI;
  const { computeEntities, drawPixelRunner, drawPixelBall, drawPixelLine, drawPixelEllipseOutline } = App.MatchSprites;

  function draw(ctx, size, matchState) {
    const { w, h } = size;
    const padL = 24;
    const padR = 24;
    const padT = 22;
    const padB = 22;
    const fw = w - padL - padR;
    const fh = h - padT - padB;
    const cellX = fw / GRID_ROWS; // 40 rows along horizontal length (1..40)
    const cellY = fh / GRID_COLS; // 26 columns along vertical width (A..Z)
    const cellSize = Math.min(cellX, cellY);
    const t = matchState.playTime;
    const monoFont = getMonoFont();

    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, w, h);

    // Mowed evening stadium grass stripes
    const stripes = 10;
    const sw = fw / stripes;
    for (let i = 0; i < stripes; i++) {
      ctx.fillStyle = i % 2 === 0 ? '#316e2e' : '#397c35';
      ctx.fillRect(Math.floor(padL + i * sw), padT, Math.ceil(sw), fh);
    }

    // Subtle 40x26 tactical grid overlay
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let r = 0; r <= GRID_ROWS; r++) {
      const x = Math.round(padL + r * cellX) + 0.5;
      ctx.moveTo(x, padT);
      ctx.lineTo(x, padT + fh);
    }
    for (let c = 0; c <= GRID_COLS; c++) {
      const y = Math.round(padT + c * cellY) + 0.5;
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + fw, y);
    }
    ctx.stroke();

    // Coordinate labels along pitch edges (1..40 top/bottom, A..Z left/right)
    const labelSize = Math.max(8, Math.min(10, Math.floor(cellSize * 0.72)));
    ctx.font = `400 ${labelSize}px ${monoFont}`;
    ctx.fillStyle = 'rgba(203, 226, 245, 0.7)';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    const rowStep = cellX >= 15 ? 1 : 2;
    for (let r = 1; r <= GRID_ROWS; r++) {
      if (r % rowStep !== 0 && r !== 1 && r !== GRID_ROWS) continue;
      const x = padL + (r - 0.5) * cellX;
      ctx.fillText(String(r), x, padT * 0.5);
      ctx.fillText(String(r), x, padT + fh + padB * 0.55);
    }

    const colStep = cellY >= 11 ? 1 : 2;
    for (let c = 1; c <= GRID_COLS; c++) {
      if (c % colStep !== 0 && c !== 1 && c !== GRID_COLS) continue;
      const y = padT + (c - 0.5) * cellY;
      const letter = colToLetter(c);
      ctx.fillText(letter, padL * 0.5, y + 0.5);
      ctx.fillText(letter, padL + fw + padR * 0.5, y + 0.5);
    }

    // Pixel-art regulation pitch lines & goals
    const lineStep = 2;
    const lineColor = 'rgba(255, 255, 255, 0.9)';
    const xL = Math.round(padL);
    const yT = Math.round(padT);
    const rW = Math.round(fw);
    const rH = Math.round(fh);
    const midX = Math.round(padL + fw / 2);
    const midY = Math.round(padT + fh / 2);

    function pxRectOutline(x, y, rw, rh, thickness, color) {
      ctx.fillStyle = color;
      ctx.fillRect(x, y, rw, thickness);
      ctx.fillRect(x, y + rh - thickness, rw, thickness);
      ctx.fillRect(x, y, thickness, rh);
      ctx.fillRect(x + rw - thickness, y, thickness, rh);
    }

    pxRectOutline(xL, yT, rW, rH, lineStep, lineColor);
    ctx.fillStyle = lineColor;
    ctx.fillRect(midX - 1, yT, lineStep, rH);

    // Pixelated center circle & center spot
    const centerR = Math.round(fh * 0.14);
    drawPixelEllipseOutline(ctx, midX, midY, centerR, centerR, lineStep, lineColor);
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(midX - 2, midY - 2, 4, 4);

    // Penalty boxes & penalty spots
    const boxW = Math.round(fw * 0.16);
    const boxH = Math.round(fh * 0.56);
    const boxY = Math.round(midY - boxH / 2);
    pxRectOutline(xL, boxY, boxW, boxH, lineStep, lineColor);
    pxRectOutline(xL + rW - boxW, boxY, boxW, boxH, lineStep, lineColor);

    const sixW = Math.round(fw * 0.055);
    const sixH = Math.round(fh * 0.28);
    const sixY = Math.round(midY - sixH / 2);
    pxRectOutline(xL, sixY, sixW, sixH, lineStep, 'rgba(255, 255, 255, 0.78)');
    pxRectOutline(xL + rW - sixW, sixY, sixW, sixH, lineStep, 'rgba(255, 255, 255, 0.78)');

    // Penalty spots & pixel-art penalty arcs (D-arcs outside both penalty boxes)
    const spotOffset = Math.round(fw * 0.105);
    const leftSpotX = xL + spotOffset;
    const rightSpotX = xL + rW - spotOffset;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(leftSpotX - 1, midY - 1, 3, 3);
    ctx.fillRect(rightSpotX - 1, midY - 1, 3, 3);

    const arcDist = boxW - spotOffset;
    if (centerR > arcDist) {
      const arcHalf = Math.acos(arcDist / centerR);
      const drawArc2D = (cx, startAng, endAng) => {
        const steps = 16;
        let prev = null;
        for (let i = 0; i <= steps; i++) {
          const ang = startAng + (i / steps) * (endAng - startAng);
          const pt = { x: cx + Math.cos(ang) * centerR, y: midY + Math.sin(ang) * centerR };
          if (prev) drawPixelLine(ctx, prev.x, prev.y, pt.x, pt.y, lineStep, lineColor);
          prev = pt;
        }
      };
      drawArc2D(leftSpotX, -arcHalf, arcHalf);
      drawArc2D(rightSpotX, Math.PI - arcHalf, Math.PI + arcHalf);
    }

    // Pixel-art goals with checkered pixel net & chunky posts
    const goalW = 10;
    const goalH = Math.round(fh * 0.18);
    const goalY = Math.round(midY - goalH / 2);

    function drawPixelGoal2D(gx, isLeft) {
      // Dark outer backing
      ctx.fillStyle = 'rgba(6, 16, 34, 0.45)';
      ctx.fillRect(gx, goalY, goalW, goalH);

      // Pixel mesh net
      ctx.fillStyle = 'rgba(255, 255, 255, 0.28)';
      for (let ny = goalY + 2; ny < goalY + goalH - 2; ny += 4) {
        ctx.fillRect(gx + 2, ny, goalW - 4, 1);
      }
      for (let nx = gx + 2; nx < gx + goalW - 1; nx += 4) {
        ctx.fillRect(nx, goalY + 2, 1, goalH - 4);
      }

      // Goal frame & chunky pixel posts
      pxRectOutline(gx, goalY, goalW, goalH, 2, '#ffffff');
      const postX = isLeft ? gx + goalW - 3 : gx - 1;
      ctx.fillStyle = '#061022';
      ctx.fillRect(postX - 1, goalY - 2, 6, 6);
      ctx.fillRect(postX - 1, goalY + goalH - 4, 6, 6);
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(postX, goalY - 1, 4, 4);
      ctx.fillRect(postX, goalY + goalH - 3, 4, 4);
    }

    drawPixelGoal2D(xL - goalW, true);
    drawPixelGoal2D(xL + rW, false);

    // Players & ball
    const { ball, players } = computeEntities(matchState, t);
    const px = Math.max(1.5, Math.round((cellSize / 8) * 2) / 2);
    const strideFrame = Math.floor(t * 2.4) % 2;

    players.forEach((p) => {
      drawPixelRunner(ctx, padL + p.u * fw, padT + p.v * fh, p.shirtColor, p.num, p.phaseOffset, p.dir, px, strideFrame, monoFont);
    });

    const bR = Math.max(3.5, Math.round(cellSize * 0.25));
    drawPixelBall(ctx, padL + ball.u * fw, padT + ball.v * fh, bR, t);
  }

  App.MatchRenderer2D = { draw };
})(window.YNWA = window.YNWA || {});

