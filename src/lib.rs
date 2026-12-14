use pyo3::prelude::*;
use rand::{rngs::StdRng, Rng, SeedableRng};

#[derive(Clone, Copy)]
struct Agent {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

#[pyclass]
struct Boids {
    agents: Vec<Agent>,
    width: f64,
    height: f64,
    #[pyo3(get, set)]
    perception: f64,
    #[pyo3(get, set)]
    separation_distance: f64,
    #[pyo3(get, set)]
    separation_weight: f64,
    #[pyo3(get, set)]
    alignment_weight: f64,
    #[pyo3(get, set)]
    cohesion_weight: f64,
    #[pyo3(get, set)]
    max_speed: f64,
    #[pyo3(get, set)]
    max_force: f64,
}

fn limit(x: f64, y: f64, max: f64) -> (f64, f64) {
    let mag = (x * x + y * y).sqrt();
    if mag > max && mag > 0.0 { (x * max / mag, y * max / mag) } else { (x, y) }
}

#[pymethods]
impl Boids {
    #[new]
    #[pyo3(signature = (count=120, width=900.0, height=650.0, seed=7))]
    fn new(count: usize, width: f64, height: f64, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let agents = (0..count).map(|_| {
            let angle = rng.gen_range(0.0..std::f64::consts::TAU);
            let speed = rng.gen_range(35.0..75.0);
            Agent {
                x: rng.gen_range(0.0..width.max(1.0)),
                y: rng.gen_range(0.0..height.max(1.0)),
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
            }
        }).collect();
        Self {
            agents, width, height, perception: 75.0, separation_distance: 25.0,
            separation_weight: 1.7, alignment_weight: 1.0, cohesion_weight: 0.8,
            max_speed: 115.0, max_force: 65.0,
        }
    }

    fn step(&mut self, dt: f64) {
        let snapshot = self.agents.clone();
        let dt = dt.clamp(0.0, 0.05);
        for (i, current) in snapshot.iter().enumerate() {
            let mut sep = (0.0, 0.0);
            let mut align = (0.0, 0.0);
            let mut center = (0.0, 0.0);
            let mut neighbours = 0.0;
            let mut close = 0.0;

            for (j, other) in snapshot.iter().enumerate() {
                if i == j { continue; }
                let dx = other.x - current.x;
                let dy = other.y - current.y;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance < self.perception && distance > 0.0001 {
                    align.0 += other.vx;
                    align.1 += other.vy;
                    center.0 += other.x;
                    center.1 += other.y;
                    neighbours += 1.0;
                    if distance < self.separation_distance {
                        sep.0 -= dx / distance;
                        sep.1 -= dy / distance;
                        close += 1.0;
                    }
                }
            }

            let mut ax = 0.0;
            let mut ay = 0.0;
            if neighbours > 0.0 {
                align.0 /= neighbours; align.1 /= neighbours;
                let desired = limit(align.0, align.1, self.max_speed);
                let steer = limit(desired.0 - current.vx, desired.1 - current.vy, self.max_force);
                ax += steer.0 * self.alignment_weight;
                ay += steer.1 * self.alignment_weight;

                center.0 = center.0 / neighbours - current.x;
                center.1 = center.1 / neighbours - current.y;
                let desired = limit(center.0, center.1, self.max_speed);
                let steer = limit(desired.0 - current.vx, desired.1 - current.vy, self.max_force);
                ax += steer.0 * self.cohesion_weight;
                ay += steer.1 * self.cohesion_weight;
            }
            if close > 0.0 {
                sep.0 /= close; sep.1 /= close;
                let desired = limit(sep.0, sep.1, self.max_speed);
                let steer = limit(desired.0 - current.vx, desired.1 - current.vy, self.max_force);
                ax += steer.0 * self.separation_weight;
                ay += steer.1 * self.separation_weight;
            }

            let agent = &mut self.agents[i];
            agent.vx += ax * dt;
            agent.vy += ay * dt;
            (agent.vx, agent.vy) = limit(agent.vx, agent.vy, self.max_speed);
            agent.x = (agent.x + agent.vx * dt).rem_euclid(self.width.max(1.0));
            agent.y = (agent.y + agent.vy * dt).rem_euclid(self.height.max(1.0));
        }
    }

    fn positions(&self) -> Vec<(f64, f64)> {
        self.agents.iter().map(|a| (a.x, a.y)).collect()
    }

    fn count(&self) -> usize { self.agents.len() }
}

#[pymodule]
fn _engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Boids>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_keeps_agents_inside_world() {
        let mut sim = Boids::new(40, 320.0, 240.0, 42);
        for _ in 0..100 { sim.step(1.0 / 60.0); }
        assert_eq!(sim.count(), 40);
        for a in sim.agents {
            assert!(a.x >= 0.0 && a.x < 320.0);
            assert!(a.y >= 0.0 && a.y < 240.0);
        }
    }
}
