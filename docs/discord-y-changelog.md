# Discord(Y) 2.1.0

Base YapFast intégrale `v0.5.0-nightly.20261128.22`
(`cfa11e7cad4849dd4b29307ef862ac4216deb6c7`).

- La liste des salons conserve sa position pendant le déplacement d’une personne ou d’un salon. La molette applique chaque cran directement.
- Appels et streams : reprise après une indisponibilité temporaire du réseau. Le correctif YapFast [#479](https://github.com/yapfast/yapfast/pull/479) traite un tampon UDP Windows saturé comme une perte de paquet.
- Affichage des amis au démarrage [#434](https://github.com/yapfast/yapfast/pull/434) et débordement des indicateurs de parole [#417](https://github.com/yapfast/yapfast/pull/417).
- Préréglage Discord Classic avec 14 événements. Les 13 fichiers originaux sont téléchargés à la demande depuis Discord. Le message et la mention partagent le même fichier.
