from flock import Boids


def test_agents_remain_in_world_after_updates():
    sim = Boids(50, 320, 240, seed=42)
    for _ in range(120):
        sim.step(1 / 60)
    assert sim.count() == 50
    for x, y in sim.positions():
        assert 0 <= x < 320
        assert 0 <= y < 240


def test_seed_is_reproducible():
    first = Boids(5, 100, 100, seed=9).positions()
    second = Boids(5, 100, 100, seed=9).positions()
    assert first == second
