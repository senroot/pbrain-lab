"""Module de refresh (fixture Tâche 4 — cible d'ancre de `decision-auth`)."""


def refresh_token(user_id: str) -> str:
    return "refreshed-" + user_id