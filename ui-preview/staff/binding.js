// The stamping is drawn at the printed size of each leaf so its fine lines stay sharp.
(() => {
  const tau = 2 * Math.PI;
  const radians = degrees => degrees * Math.PI / 180;
  const petal = new Path2D("M0 1 C-1 -1 -5 -3 -5 -7 Q-5 -10 -2 -11 L0 -9.1 L2 -11 Q5 -10 5 -7 C5 -3 1 -1 0 1Z");
  const blade = new Path2D("M0 0 Q-5 -5 -1 -15 Q5 -9 0 0Z");
  const stroke = (pen, d) => pen.stroke(new Path2D(d));

  function flower(pen, x, y, scale, angle) {
    pen.save();
    pen.translate(x, y);
    pen.rotate(radians(angle));
    pen.scale(scale, scale);
    for (let i = 0; i < 5; i++) {
      pen.fill(petal);
      pen.stroke(petal);
      stroke(pen, "M0 -2 L-1.1 -6.3 M.6 -2.2 L2.1 -5");
      pen.rotate(tau / 5);
    }
    pen.beginPath();
    pen.arc(0, 0, 1.65, 0, tau);
    pen.stroke();
    pen.restore();
  }

  function leaf(pen, x, y, scale, angle) {
    pen.save();
    pen.translate(x, y);
    pen.rotate(radians(angle));
    pen.scale(scale, scale);
    pen.fill(blade);
    pen.stroke(blade);
    stroke(pen, "M0 0 Q-.7 -7 -1 -12");
    pen.restore();
  }

  // Branch drawn upwards from its root. The small forks each carry a bud or a blossom.
  function bough(pen) {
    stroke(pen, "M0 0 C24 -26 24 -59 10 -87 S-1 -141 22 -166 Q34 -182 33 -204");
    stroke(pen, "M1 -1 C19 -17 28 -53 17 -74 M13 -80 Q32 -94 36 -113 M8 -92 Q-9 -96 -12 -111 M5 -119 Q-9 -125 -15 -138 M12 -152 Q31 -148 41 -168 M28 -177 Q18 -187 17 -194");
    leaf(pen, 21, -44, 1.15, 41);
    leaf(pen, 21, -53, 1.03, -37);
    leaf(pen, 26, -93, .78, 63);
    leaf(pen, 3, -130, .83, 18);
    leaf(pen, 33, -157, .8, 34);
    leaf(pen, 32, -192, .72, 39);
    flower(pen, 36, -113, .93, -13);
    flower(pen, -12, -111, .7, 25);
    flower(pen, -15, -138, .9, 9);
    flower(pen, 40, -168, .72, 32);
    flower(pen, 17, -194, .53, -9);
    flower(pen, 33, -206, .56, 24);
  }

  function corner(pen, x, y, dx, dy, size) {
    pen.save();
    pen.translate(x, y);
    pen.scale(dx * size, dy * size);
    stroke(pen, "M0 41 V0 H43 M4 31 V4 H33 M2 17 Q13 16 16 2 M2 24 Q15 21 22 5");
    leaf(pen, 8, 9, .55, 127);
    pen.restore();
  }

  function decorate(canvas) {
    const bounds = canvas.getBoundingClientRect();
    if (!bounds.width || !bounds.height) return;
    const ratio = Math.min(window.devicePixelRatio || 1, 3);
    canvas.width = Math.round(bounds.width * ratio);
    canvas.height = Math.round(bounds.height * ratio);
    const pen = canvas.getContext("2d");
    if (!pen) return;
    const width = 400;
    const height = bounds.height * width / bounds.width;
    const mobile = window.matchMedia("(max-width: 700px)").matches;
    pen.scale(canvas.width / width, canvas.height / height);
    pen.lineJoin = "round";
    pen.lineCap = "round";
    const edge = mobile ? 9 : 10;
    pen.strokeStyle = "#ad874a85";
    pen.fillStyle = "#c09b6422";
    pen.lineWidth = .5;
    pen.strokeRect(edge, edge, width - 2 * edge, height - 2 * edge);
    corner(pen, width - edge - 2, height - edge - 2, -1, -1, .49);
    pen.translate(width - edge, edge);
    pen.rotate(radians(-146));
    pen.scale(mobile ? .38 : .50, mobile ? .38 : .50);
    pen.strokeStyle = "#ad815776";
    pen.fillStyle = "#e2b0a34b";
    pen.lineWidth = 1.05;
    bough(pen);
  }
  const paper = document.querySelector(".endpaper");
  const observer = new ResizeObserver(() => decorate(paper));
  observer.observe(paper);
})();
