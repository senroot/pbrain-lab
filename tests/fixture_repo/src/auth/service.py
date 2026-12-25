"""Service d'authentification (fixture Tâche 3)."""


def refreshToken(user_id: str) -> str:
    """Renvoie un jeton rafraîchi pour l'utilisateur."""
    return "token-" + user_id