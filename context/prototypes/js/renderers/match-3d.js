/* Match 3D Broadcast Renderer (pinhole camera, raked stadium bowl, perspective pitch & goals) */
(function (App) {
  'use strict';

  const { GRID_COLS, GRID_ROWS } = App.Config;
  const { getMonoFont } = App.UI;
  const { computeEntities, drawPixelRunner, drawPixelBall } = App.MatchSprites;

  const PITCH_L = 104.6;
  const PITCH_W = 68.0;

  const CROWD_COLORS = [
    'rgba(74, 108, 152, 0.78)',
    'rgba(132, 74, 82, 0.76)',
    'rgba(146, 128, 86, 0.72)',
    'rgba(94, 112, 134, 0.80)',
    'rgba(158, 168, 180, 0.68)',
    'rgba(68, 122, 114, 0.74)',
    'rgba(114, 96, 136, 0.72)',
    'rgba(52, 74, 108, 0.82)',
  ];

  function createCamera(w, h) {
    const camY = 74;
    const camZ = 102;
    const targetY = -2;
    const fovRad = (35.8 * Math.PI) / 180;

    const fwdLen = Math.hypot(targetY - camY, -camZ);
    const fwdY = (targetY - camY) / fwdLen;
    const fwdZ = -camZ / fwdLen;
    const upY = fwdZ;
    const upZ = -fwdY;
    const focal = (h * 0.5) / Math.tan(fovRad * 0.5);
    const czRef = (0 - camY) * fwdY + (0 - camZ) * fwdZ;

    function projectWorld(X, Y, Z = 0) {
      const dy = Y - camY;
      const dz = Z - camZ;
      const cy = dy * upY + dz * upZ;
      const cz = Math.max(1, dy * fwdY + dz * fwdZ);
      return {
        x: w * 0.5 + (X / cz) * focal,
        y: h * 0.5 - (cy / cz) * focal,
        scale: Math.max(0.4, (czRef / cz) * 0.94),
      };
    }

    function project(u, v, zMeters = 0) {
      return projectWorld((u - 0.5) * PITCH_L, (v - 0.5) * PITCH_W, zMeters);
    }

    return { projectWorld, project };
  }

  function drawQuad(ctx, p1, p2, p3, p4, fill, stroke = null, lineW = 1) {
    ctx.beginPath();
    ctx.moveTo(p1.x, p1.y);
    ctx.lineTo(p2.x, p2.y);
    ctx.lineTo(p3.x, p3.y);
    ctx.lineTo(p4.x, p4.y);
    ctx.closePath();
    if (fill) {
      ctx.fillStyle = fill;
      ctx.fill();
    }
    if (stroke) {
      ctx.strokeStyle = stroke;
      ctx.lineWidth = lineW;
      ctx.stroke();
    }
  }

  function drawStadiumBowl(ctx, { projectWorld }) {
    const apronX = 5.5;
    const apronY = 4.5;
    const xLBase = -PITCH_L / 2 - apronX;
    const xRBase = PITCH_L / 2 + apronX;
    const yTBase = -PITCH_W / 2 - apronY;
    const yBBase = PITCH_W / 2 + apronY;
    const yBStand = yBBase + 18;

    const standRows = 10;
    const stepH = 2.4;
    const rakeRad = (34 * Math.PI) / 180;
    const stepZ = stepH * Math.tan(rakeRad);
    const wallZ = 1.2;

    // Draw from furthest/highest row down to front row (painter's order)
    for (let r = standRows - 1; r >= 0; r--) {
      const isConcourse = r === 4;
      const fillBack = isConcourse
        ? '#23478a'
        : (r > 4 ? (r % 2 === 0 ? '#11264f' : '#163163') : (r % 2 === 0 ? '#18356b' : '#1f4180'));
      const fillSide = isConcourse
        ? '#1f407d'
        : (r > 4 ? (r % 2 === 0 ? '#0e2145' : '#132b57') : (r % 2 === 0 ? '#152f61' : '#1b3a73'));
      const edgeLine = isConcourse ? 'rgba(125, 211, 252, 0.55)' : 'rgba(147, 197, 253, 0.16)';

      const z0 = wallZ + r * stepZ;
      const z1 = wallZ + (r + 1) * stepZ;
      const xL0 = xLBase - r * stepH;
      const xL1 = xLBase - (r + 1) * stepH;
      const xR0 = xRBase + r * stepH;
      const xR1 = xRBase + (r + 1) * stepH;
      const yT0 = yTBase - r * stepH;
      const yT1 = yTBase - (r + 1) * stepH;

      // Back stand row
      const bFL = projectWorld(xL0, yT0, z0);
      const bFR = projectWorld(xR0, yT0, z0);
      const bFLTop = projectWorld(xL0, yT0, z1);
      const bFRTop = projectWorld(xR0, yT0, z1);
      const bBR = projectWorld(xR1, yT1, z1);
      const bBL = projectWorld(xL1, yT1, z1);
      drawQuad(ctx, bBL, bBR, bFRTop, bFLTop, fillBack, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(ctx, bFLTop, bFRTop, bFR, bFL, '#0a1836');

      // Left stand row
      const lFT = projectWorld(xL0, yT0, z0);
      const lFB = projectWorld(xL0, yBStand, z0);
      const lFTTop = projectWorld(xL0, yT0, z1);
      const lFBTop = projectWorld(xL0, yBStand, z1);
      const lBB = projectWorld(xL1, yBStand, z1);
      const lBT = projectWorld(xL1, yT1, z1);
      drawQuad(ctx, lBT, lFTTop, lFBTop, lBB, fillSide, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(ctx, lFTTop, lFT, lFB, lFBTop, '#091530');

      // Right stand row
      const rFT = projectWorld(xR0, yT0, z0);
      const rFB = projectWorld(xR0, yBStand, z0);
      const rFTTop = projectWorld(xR0, yT0, z1);
      const rFBTop = projectWorld(xR0, yBStand, z1);
      const rBB = projectWorld(xR1, yBStand, z1);
      const rBT = projectWorld(xR1, yT1, z1);
      drawQuad(ctx, rFTTop, rBT, rBB, rFBTop, fillSide, edgeLine, isConcourse ? 1.5 : 0.7);
      drawQuad(ctx, rFT, rFTTop, rFBTop, rFB, '#091530');

      if (!isConcourse) {
        drawCrowdRow(ctx, projectWorld, r, { xL0, xL1, xR0, xR1, yT0, yT1, yBStand, z1 });
      }
    }

    // Stair aisles perpendicular to touchlines
    ctx.strokeStyle = 'rgba(6, 14, 32, 0.78)';
    ctx.lineWidth = 3.2;
    const zTop = wallZ + standRows * stepZ;
    const yTopOuter = yTBase - standRows * stepH;
    const xLeftOuter = xLBase - standRows * stepH;
    const xRightOuter = xRBase + standRows * stepH;

    [0.15, 0.32, 0.5, 0.68, 0.85].forEach((fu) => {
      const ax = xLBase + (xRBase - xLBase) * fu;
      const p0 = projectWorld(ax, yTBase, wallZ);
      const p1 = projectWorld(ax, yTopOuter, zTop);
      ctx.beginPath();
      ctx.moveTo(p0.x, p0.y);
      ctx.lineTo(p1.x, p1.y);
      ctx.stroke();
    });

    [0.28, 0.68].forEach((fv) => {
      const ay = yTBase + (yBBase - yTBase) * fv;
      const l0 = projectWorld(xLBase, ay, wallZ);
      const l1 = projectWorld(xLeftOuter, ay, zTop);
      ctx.beginPath();
      ctx.moveTo(l0.x, l0.y);
      ctx.lineTo(l1.x, l1.y);
      ctx.stroke();

      const r0 = projectWorld(xRBase, ay, wallZ);
      const r1 = projectWorld(xRightOuter, ay, zTop);
      ctx.beginPath();
      ctx.moveTo(r0.x, r0.y);
      ctx.lineTo(r1.x, r1.y);
      ctx.stroke();
    });

    // Low perimeter wall & grass apron
    const apronTL = projectWorld(xLBase, yTBase, 0);
    const apronTR = projectWorld(xRBase, yTBase, 0);
    const apronBL = projectWorld(xLBase, yBStand, 0);
    const apronBR = projectWorld(xRBase, yBStand, 0);
    const wallTL = projectWorld(xLBase, yTBase, wallZ);
    const wallTR = projectWorld(xRBase, yTBase, wallZ);
    const wallBL = projectWorld(xLBase, yBStand, wallZ);
    const wallBR = projectWorld(xRBase, yBStand, wallZ);

    drawQuad(ctx, wallTL, wallTR, apronTR, apronTL, '#0f234a', 'rgba(125,211,252,0.35)', 1.2);
    drawQuad(ctx, wallTL, apronTL, apronBL, wallBL, '#0d1e40', 'rgba(125,211,252,0.28)', 1.2);
    drawQuad(ctx, wallTR, wallBR, apronBR, apronTR, '#0d1e40', 'rgba(125,211,252,0.28)', 1.2);
    drawQuad(ctx, apronTL, apronTR, apronBR, apronBL, '#245222');
  }

  function drawCrowdRow(ctx, projectWorld, r, geom) {
    const { xL0, xL1, xR0, xR1, yT0, yT1, yBStand, z1 } = geom;

    for (let sub = 0; sub < 2; sub++) {
      const frac = sub === 0 ? 0.25 : 0.72;
      const ySub = yT0 + (yT1 - yT0) * frac;
      const xSubL = xL0 + (xL1 - xL0) * frac;
      const xSubR = xR0 + (xR1 - xR0) * frac;
      const zSub = z1 + (sub === 0 ? 0.15 : 0.35);

      // Back stand crowd
      const backDots = 128;
      for (let k = 1; k < backDots; k++) {
        const hash = (k * 23 + r * 41 + sub * 13) % 19;
        if (hash < 15) {
          const uPos = (k + sub * 0.5) / backDots;
          const pt = projectWorld(xSubL + (xSubR - xSubL) * uPos, ySub, zSub);
          const sz = Math.max(2, Math.round(3.0 * pt.scale));
          ctx.fillStyle = CROWD_COLORS[hash % CROWD_COLORS.length];
          ctx.fillRect(Math.round(pt.x - sz * 0.5), Math.round(pt.y - sz), sz, sz);
        }
      }

      // Left & right stand crowd
      const sideDots = 64;
      for (let k = 1; k < sideDots; k++) {
        const hash = (k * 19 + r * 37 + sub * 11) % 17;
        if (hash < 13) {
          const vPos = (k + sub * 0.5) / sideDots;
          const yw = ySub + (yBStand - ySub) * vPos;

          const ptL = projectWorld(xSubL, yw, zSub);
          const szL = Math.max(2, Math.round(3.0 * ptL.scale));
          ctx.fillStyle = CROWD_COLORS[hash % CROWD_COLORS.length];
          ctx.fillRect(Math.round(ptL.x - szL * 0.5), Math.round(ptL.y - szL), szL, szL);

          const ptR = projectWorld(xSubR, yw, zSub);
          const szR = Math.max(2, Math.round(3.0 * ptR.scale));
          ctx.fillStyle = CROWD_COLORS[(hash + 3) % CROWD_COLORS.length];
          ctx.fillRect(Math.round(ptR.x - szR * 0.5), Math.round(ptR.y - szR), szR, szR);
        }
      }
    }
  }

  function drawPitchSurface(ctx, { project }) {
    const stripes = 10;
    for (let i = 0; i < stripes; i++) {
      const u0 = i / stripes;
      const u1 = (i + 1) / stripes;
      drawQuad(
        ctx,
        project(u0, 0),
        project(u1, 0),
        project(u1, 1),
        project(u0, 1),
        i % 2 === 0 ? '#316e2e' : '#397c35'
      );
    }

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.88)';
    ctx.lineWidth = 1.8;
    drawQuad(ctx, project(0, 0), project(1, 0), project(1, 1), project(0, 1), null, 'rgba(255,255,255,0.9)', 2);

    const midTop = project(0.5, 0);
    const midBot = project(0.5, 1);
    ctx.beginPath();
    ctx.moveTo(midTop.x, midTop.y);
    ctx.lineTo(midBot.x, midBot.y);
    ctx.stroke();

    // Perspective center circle
    ctx.beginPath();
    const steps = 40;
    for (let i = 0; i <= steps; i++) {
      const ang = (i / steps) * Math.PI * 2;
      const pt = project(0.5 + 0.088 * Math.cos(ang), 0.5 + 0.135 * Math.sin(ang));
      if (i === 0) ctx.moveTo(pt.x, pt.y);
      else ctx.lineTo(pt.x, pt.y);
    }
    ctx.closePath();
    ctx.stroke();

    const cSpot = project(0.5, 0.5);
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(cSpot.x, cSpot.y, 2.5, 0, Math.PI * 2);
    ctx.fill();

    // Penalty & 6-yard boxes
    drawQuad(ctx, project(0, 0.22), project(0.16, 0.22), project(0.16, 0.78), project(0, 0.78), null, 'rgba(255,255,255,0.88)', 1.6);
    drawQuad(ctx, project(0.84, 0.22), project(1, 0.22), project(1, 0.78), project(0.84, 0.78), null, 'rgba(255,255,255,0.88)', 1.6);
    drawQuad(ctx, project(0, 0.36), project(0.055, 0.36), project(0.055, 0.64), project(0, 0.64), null, 'rgba(255,255,255,0.82)', 1.4);
    drawQuad(ctx, project(0.945, 0.36), project(1, 0.36), project(1, 0.64), project(0.945, 0.64), null, 'rgba(255,255,255,0.82)', 1.4);
  }

  function drawCornerFlag(ctx, { project }, u, v, flagDir) {
    const base = project(u, v, 0);
    const top = project(u, v, 2.2);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.9)';
    ctx.lineWidth = Math.max(1.2, 1.5 * base.scale);
    ctx.beginPath();
    ctx.moveTo(base.x, base.y);
    ctx.lineTo(top.x, top.y);
    ctx.stroke();

    ctx.fillStyle = '#f59e0b';
    ctx.beginPath();
    ctx.moveTo(top.x, top.y);
    ctx.lineTo(top.x + flagDir * 7 * base.scale, top.y + 2.5 * base.scale);
    ctx.lineTo(top.x, top.y + 5 * base.scale);
    ctx.closePath();
    ctx.fill();
  }

  function drawGoal(ctx, { project }, side) {
    const uLine = side === -1 ? 0 : 1;
    const uBack = side === -1 ? -0.036 : 1.036;
    const vFar = 0.405;
    const vNear = 0.595;
    const goalH = 3.6;

    const gFarBot = project(uLine, vFar, 0);
    const gFarTop = project(uLine, vFar, goalH);
    const gNearBot = project(uLine, vNear, 0);
    const gNearTop = project(uLine, vNear, goalH);

    const bFarBot = project(uBack, vFar, 0);
    const bFarTop = project(uBack, vFar, goalH * 0.86);
    const bNearBot = project(uBack, vNear, 0);
    const bNearTop = project(uBack, vNear, goalH * 0.86);

    const netFill = 'rgba(255, 255, 255, 0.14)';
    const netStroke = 'rgba(255, 255, 255, 0.28)';
    drawQuad(ctx, bFarBot, bFarTop, bNearTop, bNearBot, netFill, netStroke, 1);
    drawQuad(ctx, gFarTop, bFarTop, bNearTop, gNearTop, 'rgba(255,255,255,0.10)', netStroke, 1);
    drawQuad(ctx, gFarBot, gFarTop, bFarTop, bFarBot, netFill, netStroke, 1);
    drawQuad(ctx, gNearBot, gNearTop, bNearTop, bNearBot, 'rgba(255,255,255,0.18)', netStroke, 1);

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.18)';
    ctx.lineWidth = 0.8;
    for (let i = 1; i <= 3; i++) {
      const f = i / 4;
      const pA = project(uBack, vFar + (vNear - vFar) * f, 0);
      const pB = project(uBack, vFar + (vNear - vFar) * f, goalH * 0.86);
      ctx.beginPath();
      ctx.moveTo(pA.x, pA.y);
      ctx.lineTo(pB.x, pB.y);
      ctx.stroke();
    }

    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 2.4;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(gFarBot.x, gFarBot.y);
    ctx.lineTo(gFarTop.x, gFarTop.y);
    ctx.lineTo(gNearTop.x, gNearTop.y);
    ctx.lineTo(gNearBot.x, gNearBot.y);
    ctx.stroke();
  }

  function draw(ctx, size, matchState) {
    const { w, h } = size;
    const t = matchState.playTime;
    const monoFont = getMonoFont();

    ctx.imageSmoothingEnabled = true;
    ctx.clearRect(0, 0, w, h);

    ctx.fillStyle = '#061022';
    ctx.fillRect(0, 0, w, h);

    const cam = createCamera(w, h);
    const pTL = cam.project(0, 0, 0);
    const pBL = cam.project(0, 1, 0);
    const pBR = cam.project(1, 1, 0);
    const baseCell = Math.min((pBR.x - pBL.x) / GRID_ROWS, (pBL.y - pTL.y) / GRID_COLS);

    drawStadiumBowl(ctx, cam);
    drawPitchSurface(ctx, cam);

    // Far corner flags & 3D goals
    drawCornerFlag(ctx, cam, 0, 0, 1);
    drawCornerFlag(ctx, cam, 1, 0, -1);
    drawGoal(ctx, cam, -1);
    drawGoal(ctx, cam, 1);

    // Depth-sorted entities (22 players + ball)
    const { ball, players } = computeEntities(matchState, t);
    const basePx = Math.max(1.5, Math.round((baseCell / 7.8) * 2) / 2);
    const baseBallR = Math.max(3.5, baseCell * 0.25);
    const strideFrame = Math.floor(t * 2.4) % 2;

    const renderables = [
      ...players.map((p) => ({ kind: 'player', v: p.v, data: p })),
      { kind: 'ball', v: ball.v, data: ball },
    ].sort((a, b) => a.v - b.v);

    renderables.forEach((item) => {
      if (item.kind === 'player') {
        const p = item.data;
        const pr = cam.project(p.u, p.v, 0);
        const scaledPx = basePx * pr.scale;
        drawPixelRunner(ctx, pr.x, pr.y - 4.4 * scaledPx, p.shirtColor, p.num, p.phaseOffset, p.dir, scaledPx, strideFrame, monoFont);
      } else {
        const b = item.data;
        const pr = cam.project(b.u, b.v, 0);
        const r = baseBallR * pr.scale;
        drawPixelBall(ctx, pr.x, pr.y - r * 0.7, r, t);
      }
    });

    // Near corner flags on top
    drawCornerFlag(ctx, cam, 0, 1, 1);
    drawCornerFlag(ctx, cam, 1, 1, -1);
  }

  App.MatchRenderer3D = { draw };
})(window.YNWA = window.YNWA || {});

