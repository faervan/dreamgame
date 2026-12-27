- [ ] separate movement events from other player actions

# Bugs
- [ ] camera crash `at game/src/camera/movement.rs:19:45`: `assertion failed: normalized.is_finite()`
    to trigger: quickly zoom in and out while walking such that an object comes to block the line of sight from camera to player
