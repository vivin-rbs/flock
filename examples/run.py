"""Run the interactive FLOCK visualisation."""

import math
import sys

import pygame

from flock import Boids

WIDTH, HEIGHT = 1000, 700
BACKGROUND = (13, 17, 25)
DOT = (224, 235, 255)
ACCENT = (102, 190, 255)


def main():
    pygame.init()
    screen = pygame.display.set_mode((WIDTH, HEIGHT))
    pygame.display.set_caption("FLOCK — artificial life")
    clock = pygame.time.Clock()
    sim = Boids(150, WIDTH, HEIGHT, seed=12)
    paused = False
    show_trails = False
    font = pygame.font.Font(None, 24)

    running = True
    while running:
        dt = min(clock.tick(60) / 1000.0, 0.05)
        for event in pygame.event.get():
            if event.type == pygame.QUIT:
                running = False
            elif event.type == pygame.KEYDOWN:
                if event.key == pygame.K_SPACE:
                    paused = not paused
                elif event.key == pygame.K_r:
                    sim = Boids(150, WIDTH, HEIGHT, seed=12)
                elif event.key == pygame.K_t:
                    show_trails = not show_trails
                elif event.key == pygame.K_UP:
                    sim.perception = min(180, sim.perception + 5)
                elif event.key == pygame.K_DOWN:
                    sim.perception = max(10, sim.perception - 5)

        if not paused:
            sim.step(dt)

        if not show_trails:
            screen.fill(BACKGROUND)
        else:
            overlay = pygame.Surface((WIDTH, HEIGHT), pygame.SRCALPHA)
            overlay.fill((13, 17, 25, 35))
            screen.blit(overlay, (0, 0))

        for x, y in sim.positions():
            pygame.draw.circle(screen, DOT, (int(x), int(y)), 3)
        status = "PAUSED" if paused else "RUNNING"
        label = font.render(
            f"FLOCK  /  {status}    agents: {sim.count()}    perception: {sim.perception:.0f}px",
            True, ACCENT,
        )
        screen.blit(label, (18, 18))
        help_text = font.render("SPACE pause  ·  R reset  ·  T trails  ·  ↑/↓ perception", True, (145, 158, 180))
        screen.blit(help_text, (18, HEIGHT - 30))
        pygame.display.flip()

    pygame.quit()
    sys.exit(0)


if __name__ == "__main__":
    main()
