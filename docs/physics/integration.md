# Time integration and events

Learn how HPR Sim steps a flight through time, stops exactly at set times such as burnout, and finds
events such as apogee and landing.

## In short

- **What it models:** stepping a flight through time, by Dormand-Prince 5(4), which adapts its
  steps to an error tolerance, or fixed-step Runge-Kutta (RK4). It lands exactly on set times such
  as burnout, and finds events such as apogee.
- **Sources:** Dormand and Prince (1980); Hairer, Nørsett and Wanner's *Solving Ordinary
  Differential Equations I* (1993), whose `DOPRI5` code the port follows. Brent (1973) gives
  the root finding that locates events.
- **How well it is validated:** by analytic and unit tests, and in part, together with the
  rigid-body equations, against the codes of one of NASA's check cases; not yet against a real
  flight. Its
  step counts match an independent transcription of `DOPRI5`, and
  its error shrinks as theory predicts. In an exactly solvable flight with drag, apogee, deployment
  and landing times are right to 2e-8 s at default tolerances. On NASA's tumbling brick, with
  the one named model difference taken off, the default tolerances leave the body rates within
  1e-6 deg/s of the code nearest them over the 30 s. That is one of two codes that
  agree with each other; the other two kept codes are further off
  ([a free body against NASA's check cases](flight.md#a-free-body-against-nasas-check-cases)).
- **What it leaves out:** it can't detect a stiff problem, where very fast, heavily damped motion
  forces tiny steps. The run then stops with an error. Fixed 10 ms RK4 steps can diverge for a
  light body under a big canopy. An event that crosses zero and back within one step goes unseen.

## Code and sources

Code: `hpr_sim::integrator` and `hpr_sim::events`. Decisions: [ADR-010][adr-010] (Dormand-Prince
with dense output, RK4, stop times and events).

Sources:

- **[DP80]** J. R. Dormand and P. J. Prince, "A family of embedded Runge-Kutta formulae",
  *J. Comput. Appl. Math.* 6 (1980) 19–26, doi:10.1016/0771-050X(80)90013-3. Cited, not fetched
  (the publisher refuses scripted downloads).
- **[HNW]** E. Hairer, S. P. Nørsett and G. Wanner, *Solving Ordinary Differential Equations I*,
  2nd ed., Springer, 1993. §II.1 (RK4, table 1.2), §II.2 (order conditions, table 2.2), §II.4
  (error norm, step control, starting step), §II.5 (DOPRI5, table 5.2), §II.6 (dense output).
  The PI controller is §IV.2 of volume II. Cited, not fetched.
- **[D5]** E. Hairer and G. Wanner, `DOPRI5` (Fortran, version of 2004), BSD-2-Clause, pinned as
  `hairer-dopri5` in `validation/refs.lock.toml`. It is the book's code. The port follows it:
  coefficients (`CDOPRI`), the error norm and controller (`DOPCOR`), the starting step (`HINIT`) and
  the dense output (`CONTD5`).
- **[B73]** R. P. Brent, *Algorithms for Minimization without Derivatives*, Prentice-Hall, 1973,
  ch. 4 (the zero finder). Cited, not fetched; implemented from the algorithm's description.

## Stepping and events

### Methods

- Dormand-Prince 5(4) ([DP80]; [HNW] table 5.2) has seven stages, first-same-as-last, so six new
  evaluations per step. The step advances with the fifth-order solution (local extrapolation), and
  the embedded fourth-order solution estimates the error: $\mathrm{err}_i = h \sum_j (b_j - \hat{b}_j)\, k_j$.
- The error norm ([HNW] eq. 4.11; [D5]) is:

  $$
  \begin{aligned}
  \lVert \mathrm{err} \rVert &= \sqrt{\frac{1}{N} \sum_i \left(\frac{\mathrm{err}_i}{\mathrm{sc}_i}\right)^2}, \\
  \mathrm{sc}_i &= w_i\, \mathrm{atol} \\
  &\quad + \mathrm{rtol} \\
  &\qquad \cdot \max(\lvert y_{0,i} \rvert, \lvert y_{1,i} \rvert)
  \end{aligned}
  $$

  The weights $w_i$ come from
  `OdeSystem::absolute_tolerance_weights`, so components in different units share one $\mathrm{atol}$.
  A step is accepted when $\lVert \mathrm{err} \rVert \le 1$.
- The step control ([HNW] II, §IV.2; [D5] defaults) is the PI controller, with $\beta = 0.04$:

  $$
  \begin{aligned}
  h_{\mathrm{new}} &= h / \operatorname{clamp}\left(F, \tfrac{1}{10}, 5\right), \\
  F &= \frac{\lVert \mathrm{err} \rVert^{0.2 - 0.75\beta}}{0.9\, \lVert \mathrm{err}_{\mathrm{old}} \rVert^{\beta}}
  \end{aligned}
  $$

  After a rejection, $h_{\mathrm{new}} = h/\min(5, \lVert \mathrm{err} \rVert^{0.17}/0.9)$, and the step after a rejection can't grow.
- Departures from `DOPRI5`:
  - A non-finite error estimate, or a derivative that fails in stages 2–7, counts as a rejection
    that shrinks $h$ five times. A long step's stages can probe states off the trajectory
    (negative mass, a Mach number past a table's end). The failure is reported only once the step
    can't shrink further. A failure at the step's first stage is reported at once, and so is any
    failure under RK4.
  - A final interval within the rounding of $t$, where $0.1\,h$ is at most
    $\max(\lvert t \rvert, 1) \cdot \mathrm{uround}$, counts as reached, instead of failing as too
    small.
  - A step can be shortened to land on a stop time. After that, the next call starts from the
    larger of the controller's proposal and the step the controller wanted before shortening.
  - The step size overflowing to infinity (a problem with zero error and no stop) is an error.
  - There is no stiffness detection.
- For the starting step ([HNW] §II.4; `HINIT`), $h_0 = 0.01\, \lVert y_0 \rVert / \lVert f_0 \rVert$, then one Euler step estimates
  the second derivative and

  $$
  \begin{aligned}
  h &= \min\biggl(100\, h_0, \\
  &\qquad \left(\frac{0.01}{D}\right)^{1/5}\biggr), \\
  D &= \max(\lVert f_0 \rVert, \lVert y'' \rVert)
  \end{aligned}
  $$

- With $\theta = (t - t_0)/h$ and $\Delta = y_1 - y_0$, the dense output ([HNW] §II.6; `CONTD5`) is:

  $$
  \begin{aligned}
  y(\theta) &= y_0 + \theta\, (\Delta + (1 - \theta)\, (r_2 \\
  &\quad + \theta\, (r_3 + (1 - \theta)\, r_4))), \\
  r_2 &= h k_1 - \Delta, \\
  r_3 &= \Delta - h k_7 - r_2, \\
  r_4 &= h \sum_j d_j k_j
  \end{aligned}
  $$

  It is a continuous extension of order 4, so its error inside a step is
  $O(h^5)$.
- RK4 ([HNW] table 1.2) has weights 1/6, 2/6, 2/6, 1/6 at 0, ½, ½, 1, with a fixed step. Its
  dense output is the cubic Hermite interpolant of $y_0$, $y_1$, $f_0$, $f_1$ in the same nested form without
  $r_4$ (error $O(h^4)$ inside a step). $f_1$ is the next step's $k_1$, so it costs nothing extra.

### Stop times and discontinuities

- `Integrator::advance(system, t_stop)` never steps past `t_stop`. Like `DOPRI5`, it stretches the
  last step to land on it exactly, up to a limit of 1% (never past `max_step_s`). Then `time_s()` equals
  `t_stop` bit for bit.
- The system is one `OdeSystem<N>`: the derivative, optional tolerance weights, optional events
  (`event_count`, `event_direction`, `event_value`), and `accept_step`. `accept_step` sees every
  accepted step with its dense output and can stop the run (`Advance::Stopped`). So a flight phase
  can record from, and stop on, its own state.
- A discontinuity in the right-hand side (burnout, a staging, a phase change) must be a stop time.
  An RK step across a jump drops to first order ([Loft lesson L23](../decisions-and-roadmap.md#l23)).
- The last stage of the step ending at `t_stop` is evaluated
  *at* `t_stop` and belongs to the phase before it. The first stage of the next call belongs to the
  phase after it. A system that picks its phase from $t$ alone gets one of the two wrong, so the
  caller sets the phase between calls (`integrator::tests::a_discontinuity_inside_a_step_...`).
- Each call evaluates $f(t, y)$ afresh, so the system can change between calls. The step-size
  estimate carries over.

### Events

- An event is a scalar $g(t, y)$ with a direction: rising ($g_0 < 0 \le g_1$), falling ($g_0 > 0 \ge g_1$)
  or either. The start value must be strictly on one side.
- After each accepted step, `advance` evaluates every $g$ at the step's end. For each sign change it
  finds the zero of $g(t, y_{\mathrm{dense}}(t))$ on the step with Brent's method ([B73]) to
  `EVENT_TIME_RESOLUTION_S = 1e-12 s` (plus $4\varepsilon \lvert t \rvert$). The earliest zero sets the stop.
- The integrator stops at the end of Brent's final bracket on the far side of
  the zero, with the dense output's state there. It returns `Advance::Events`, and
  `fired_events()` lists every event past its zero at that state, ascending. Coincident events,
  such as two devices set to deploy at apogee, fire together. $g$ is already past zero (or
  exactly zero) for all of them when the next call starts, so none is reported twice. The system's
  `accept_step` sees the shortened step.
- The event time is as accurate as the solution. The root finder adds at most about `2e-12 s`.
  The state at the event is the dense output's, which is fourth order for
  Dormand-Prince and third for RK4.
- Limits:
  - A function that crosses zero and returns inside one step goes unseen. Bound the step with
    `Adaptive::max_step_s` where that can happen.
  - A function that crosses and comes back to exactly zero at the step's end is reported at the
    end.
  - Events are checked only on accepted steps, never on stage values.
  - `Integrator::reset` between calls can move an event function back to its near side, by as
    little as renormalizing a quaternion. The event then fires again moments later. So normalize
    inside the system's functions rather than resetting at an event.

### Defaults and limits

- `rtol = atol = 1e-8`, no maximum step, and a limit of 10⁶ attempted steps.
- The flight keeps these defaults with unit weights. On Valetudo's flight on a K400C motor they
  took 1.13 ms to run, in a release build. The apogee came within 2e-6 m of a run at 1e-11
  ([Rigid-body flight](flight.md#integration-settings)).
- A stiff flight phase shows up as `StepTooSmall` or the step limit.
- A fixed step has to respect the drag's own time scale. Quadratic drag $\dot{v} = -k \lvert v \rvert v$, with
  $k = \rho C_D S/(2m)$, linearizes to $\lambda = 2k \lvert v \rvert$. RK4 is stable only for $h \lesssim 2.78/\lambda$. A light
  body under a big canopy is the worst case in HPR Sim. A 0.55 kg sustainer arriving at 168 m/s (551 ft/s)
  under 2 m² gives $\lambda \approx 740\,\mathrm{1/s}$. So RK4 needs $h \lesssim 3.8\,\mathrm{ms}$ and diverges at 10 ms.
  The divergence surfaces as a geodesy error from an absurd position, not as a stability message.
  The adaptive method has no such limit. Recovery descents are the place this bites, because a
  separated body can be a tenth of the stack's mass under a canopy sized for it.
- Integration runs forward only. `t_stop` can be infinite, to run until an event or a stop from
  `accept_step`. After any error, the integrator stays at its last accepted step and can resume.
  `set_step_limit` raises a spent limit.

## Verification

Unit tests in `hpr_sim::integrator::tests` and `hpr_sim::events::tests`. The numbers quoted were
measured on September 17, 2026.

- In the tableau, rows sum to $c$. The fifth-order weights satisfy all 17 order conditions to
  order 5 ([HNW] table 2.2) to 1e-14. The embedded weights satisfy orders 1–4 and miss at least one
  fifth-order condition by more than 1e-4. The dense output's weights $b(\theta)$ satisfy the conditions
  to order 4 over the range $\theta$ = 0.1 to 0.9, which pins `D1`–`D7`.
- The port matches `DOPRI5` on Hairer's driver problem, the Arenstorf orbit, at
  `rtol = atol` = 1e-4, 1e-7 and 1e-10. The evaluations (494, 1,442 and 5,060) and attempted steps
  (82, 240 and 843) equal those of an independent line-by-line transcription of `DOPCOR` and `HINIT`.
  So do the accepted steps (64, 216, 841), and the end positions to 1e-9. This pins the
  controller, the starting step and the error norm.
- Step-halving convergence on the nonlinear, non-autonomous $y' = -2ty^2$, $y = 1/(1 + t^2)$ on
  $[0, 2]$, driven through `advance`:
  - Dormand-Prince runs at a fixed step $h$, its first and largest, with tolerances too loose to
    reject. An order is the base-2 log of the ratio of two errors as the step halves.
    Over 10 to 160 steps these ratios give orders of 5.88, 5.53, 5.31, 5.17, falling toward 5.
    At 320 steps the error, 6e-15, reaches rounding. The dense output's ratios at $\theta$ = ¼, ½, ¾
    give orders of 4.81, 4.97, 4.99, 4.99.
  - RK4, 20 to 160 steps: its ratios give orders of 4.04, 4.02, 4.01. Its Hermite dense
    output's ratios give orders of 3.96, 3.99, 4.00.
- Over $[0, 10]$ with `rtol = atol` from 1e-4 to 1e-9, the error falls from 3e-5 to 3e-10.
  It is 0.22 to 0.28 of the tolerance throughout (the test's limits are 0.07 to 0.85).
- A vertical flight with quadratic drag, $v' = -g - kv \lvert v \rvert$, has a closed-form apogee
  (`testing::closed_form_quadratic_drag`, [Loft lesson L21](../decisions-and-roadmap.md#l21)). As the
  tolerance halves from 1e-5 to 2e-8, the apogee time error falls from 6e-4 s to 2e-8 s. The
  height error falls from 4e-4 m to 9e-8 m. The fall is not monotone step by step: $v \lvert v \rvert$ has a kink
  at apogee. The log-log slope of the height error against the tolerance is 1.36. The worst
  errors are 117·tol (time) and 91·tol (height).
- In a vacuum with constant thrust, burnout is a stop time ([Loft lesson L23](../decisions-and-roadmap.md#l23)). At burnout
  the state matches Tsiolkovsky's equation with gravity loss to 1e-9 relative, for both methods.
  The coast apogee is within 7e-9 s and 6e-6 m of 48.8 km (30 mi) with Dormand-Prince (20
  steps). RK4 (0.01 s) comes within 4e-11 s and 2e-8 m. Integrated straight through the
  jump, RK4 misses the velocity by 0.56 m/s (1.8 ft/s). With the stop time the miss is 1e-12 m/s.
- `cargo xtask check-cases`, held by the gate where the codes' files are fetched: NASA's check
  case 2, a brick of three unequal moments tumbling for 30 s
  ([a free body against NASA's check cases](flight.md#a-free-body-against-nasas-check-cases)).
  With the named model difference taken off, the flight at the default tolerances (1e-8) sits
  0.0000005866, 0.0000009229 and 0.0000002790 deg/s from the code nearest it in roll, pitch and
  yaw rate. That code is SIM 1 or SIM 4, which agree with each other. The flight differs from the
  other two kept codes by as much as 0.00004975 and 0.001242 deg/s. At tolerances of 1e-12 the first three fall to
  0.000000002126, 0.000000003051 and 0.000000001089 deg/s. So they are the default tolerances'
  step error, read from HPR Sim's own two flights and not from the codes. The steps are not
  checked on their own here: the gravity and rigid-body equations are in the same flight.
- Events are located within 1e-6 s ([Loft lesson L22](../decisions-and-roadmap.md#l22)):
  - For the quadratic-drag flight, the apogee, a deploy at a chosen 300 m (984 ft) going down, and landing are
    located against the closed forms. Errors: at most 2e-8 s each at the default
    tolerances, and 3e-12 to 2e-11 s with RK4 at 0.01 s. $g$ at the stop is below 1e-13.
  - For $x = \cos t$, falling zeros and extrema over a 20 s window are located to 3e-8 s (Dormand-Prince) and
    2e-9 s (RK4).
  - Restarting on an event doesn't report it again.
  - Three coincident events fire together, once per crossing.
  - Three crossings inside one RK4 step come out in time order, to 1e-12 s.
  - Where the dense output is exact ($y' = 1$), nonlinear event functions stop between 0 and
    3e-12 s past their roots, on the far side.
- Brent's method is checked on:
  - a smooth root, to 1e-14;
  - a triple root;
  - a step discontinuity (under 60 evaluations, far side returned);
  - exact zeros at the ends, a bracket that doesn't bracket and a NaN.
- These failures are reported as errors, never as a quiet stop:
  - a failing derivative (the adaptive method closes to within 1e-9 s of where it fails);
  - a blow-up ($y' = y^2$ stops near $t = 1$);
  - a step overflowing to infinity;
  - the step limit (and resuming after raising it);
  - bad settings, a backward stop and zero weights.
- Stops 1 to 40 ulps ahead of $t$ = 0, 3, 100 and 1,000 s are reached. Steps respect
  `max_step_s`. `accept_step` can stop a run. Repeated runs are bit-identical. Unknown fields and
  the old tag names are refused in settings files.

[adr-010]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0010-time-integration-dormand-prince-with-dense.md
