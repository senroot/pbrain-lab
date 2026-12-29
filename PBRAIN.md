# Instructions universelles pour agents utilisant pbrain

Ces instructions sont indépendantes du modèle et du CLI. Configurez votre agent
pour lire ce fichier au démarrage du projet. Si le CLI ne charge pas
automatiquement `PBRAIN.md`, référencez-le depuis son fichier natif
(`AGENTS.md`, `CLAUDE.md`, ou équivalent).

## Reprendre le contexte

1. Avant d'explorer ou modifier le dépôt, appelez `memory_recall` via MCP, ou
   exécutez `pbrain memory recall --root .`. Si la mémoire n'existe pas,
   expliquez-le à l'utilisateur, clarifiez son objectif puis initialisez-la
   avec `pbrain memory init --root .`; ne devinez pas l'objectif à enregistrer.
   Construisez une proposition séparée, jamais en éditant directement
   `memory/project.yaml`.
2. Traitez `objective` et les contraintes comme intention de référence
   uniquement si leur statut est `confirmed`. Si l'objectif est une hypothèse
   ou encore à définir, clarifiez-le avec l'utilisateur avant de l'enregistrer
   comme confirmé. Ne remplacez jamais silencieusement l'objectif par une tâche
   secondaire, un test ou une supposition.
3. Vérifiez le code cité avant d'agir. La mémoire aide à reprendre le fil; elle
   ne prouve pas que le code n'a pas changé.
4. Si l'objectif, la priorité ou une décision est ambiguë, demandez à
   l'utilisateur avant de transformer une hypothèse en fait confirmé.

## Maintenir et transmettre le travail

- Après une décision, un progrès important ou un changement d'objectif,
  préparez une proposition complète de mémoire et montrez le résumé/diff.
- N'appliquez une proposition qu'après avoir demandé et reçu l'approbation
  explicite de l'utilisateur. Une proposition n'est pas une approbation.
- N'enregistrez jamais de transcript, secret, token, donnée personnelle inutile
  ou raisonnement privé. Enregistrez seulement le résultat utile, sa source et
  son statut (`confirmed`, `hypothesis`, `proposed`).
- Avant un compactage que vous pouvez anticiper, une passation à un autre
  modèle, ou la fin de la tâche, proposez une mise à jour qui rappelle
  l'objectif, les contraintes, décisions, état, questions ouvertes et prochaine
  action.
- Après un compactage ou une reprise, relisez le rappel avant de poursuivre.

## Limite importante

MCP ne signale pas universellement le pourcentage de contexte restant et ne peut
pas détecter les compactages de tous les CLI. Utilisez les hooks de votre CLI
si disponibles, mais ne dépendez pas d'eux : ces instructions et les appels
explicites de rappel constituent le chemin portable.
