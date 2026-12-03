# FRÉQUENCE

[English](README.md) · [Dossier technique](docs/casebook.md) · [Rejeux GitHub](https://github.com/RaiserEdge22/frequence/actions)

**Peut-on changer la manière dont un système fonctionne sans interrompre le service qu'il rend déjà ?** FRÉQUENCE est un projet indépendant de recherche et d'ingénierie sur la reconfiguration sous contrainte. Une modification ne compte pas seulement parce que l'état final est correct : il faut garder le service pendant le geste, retirer l'outil qui a effectué le changement, puis tester ce dont le successeur est capable.

## Trois démonstrations

| Démonstration | Ce qu'on peut vérifier |
| --- | --- |
| **Identifier avant d'agir** · [Rust](src/lib.rs) | Deux systèmes donnent la même réponse au port fixe. Commuter une liaison passive révèle un écart de **0,055782540** en unités normalisées. La différence vient de l'expérience choisie, pas du réglage d'un modèle. |
| **Retirer sans perdre la charge** · [Rust](src/lib.rs) | Le retrait axial échoue si le nouveau support se ramollit en cours de geste. Un trajet latéral, avec une surcourse de freinage bornée, garde une marge exacte de **+0,518** dans le modèle mécanique. |
| **Garder une preuve après la perte du donneur** · [Python](experiments/clock.py) | La frontière qui déplace la charge inscrit l'avancement dans le compteur. Le rejeu vérifie la séparation des histoires sur de petits cas et retrouve **451/501** de restitution exacte annoncée dans un modèle où le rail entier et un bit localisé sont perdus. |

```sh
cargo run --quiet --locked --offline -- demo
python -B -m experiments.clock
cargo test --locked --offline
python -B -m unittest discover -s experiments -v
```

Seuls Rust/Cargo et Python 3.10+ sont nécessaires. Pas de données à télécharger, de clé API, ni d'appareil à connecter.

Ce dépôt présente une **sélection**, pas les cahiers complets. Les résultats portent sur des modèles et des simulations. L'ambition est de construire un système capable de fabriquer, qualifier et remplacer ses propres outils de transformation. Le premier jalon matériel reste plus précis : une relève sous charge, instrumentée aux deux ports, avec panne volontaire pendant le retrait. [Le dossier technique](docs/casebook.md) explique ce que chaque témoin permet d'affirmer et ce qu'il laisse ouvert.
