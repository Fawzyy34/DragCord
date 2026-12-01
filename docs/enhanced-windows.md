# Discord(Y) 2.1 pour Windows x64

Décompresse l’archive dans un dossier de ton choix et lance `Discord(Y).exe`.
Tu peux garder l’exécutable V1 dans son dossier d’origine.
Les données sont conservées dans `%LOCALAPPDATA%\yapfast\Yapfast Enhanced\data`.
La session Discord est enregistrée dans une entrée propre au fork du Gestionnaire
d’identifiants Windows. Pour déplacer les réglages et le cache, lance le programme
avec `--data-dir CHEMIN`. Pour découvrir l’interface avec des exemples locaux,
utilise `--preview --data-dir CHEMIN`.

Lorsque Yapfast officiel gère déjà les liens Discord, désactive cette option
dans ses paramètres avant de l’activer dans Enhanced.
L’option enregistre également le protocole `yapfast-enhanced:`.

Le lanceur `Discord(Y)-low-memory.cmd` active un mode moins gourmand
pour les miniatures de favoris GIF. Il limite à six les préparations simultanées,
téléchargements compris. Le nightly limite déjà l’encodage à deux miniatures.

La version portable se met à jour en extrayant une version Enhanced ultérieure
dans un nouveau dossier. Vérifie ses sommes SHA-256 avant de l’exécuter. Les mises
à jour automatiques nécessitent un canal signé propre au fork. Les mises à jour
de Yapfast officiel ne s’installent pas depuis Enhanced.

Discord(Y) est un client Discord tiers. Consulte les
[conditions de Discord](https://discord.com/terms) avant de connecter ton compte.
Le symbole Clyde provient des [ressources officielles de Discord](https://discord.com/branding).
L’archive source correspondante accompagne le ZIP Windows. Le fichier
`LICENSE.txt` contient la GPL, version 3 ou ultérieure. Les polices, icônes et
bibliothèques gardent leurs licences et avis dans `licenses`.

## Apparence

**Settings → Appearance** propose les palettes Discord **Light**, **Ash**,
**Dark** et **Onyx**, ainsi que **Discord Auto** qui suit le mode clair ou sombre
du système. Les couleurs de base proviennent de la feuille de styles du
[client web Discord](https://discord.com/app). L’import d’une icône de bureau
personnalisée reste disponible dans Apparence.

## Sons Discord Classic

Dans **Settings → Sounds**, sélectionne **Discord Classic**. Discord(Y) récupère
les fichiers audio d’origine depuis le CDN de Discord au premier usage et les met
en cache dans le profil local. Le son `message1.mp3` est partagé par les messages
et les mentions. Les fichiers audio appartiennent à Discord et restent absents
des archives distribuées. Tes sons personnalisés restent disponibles en choisissant
un autre préréglage.

## Compilation

Ouvre le PowerShell développeur x64 de Visual Studio avec un SDK Windows.
Installe le Rust MSVC épinglé par `rust-toolchain.toml`. Ajoute au PATH LLVM avec
`clang-cl`, NASM, CMake, Ninja et Python 3.11 ou plus récent. Fais pointer
`LIBCLANG_PATH` vers le dossier de `libclang.dll`.

Récupère l’archive x64 `webrtc-win-x64-release.zip` depuis la
[release LiveKit webrtc-51ef663](https://github.com/livekit/rust-sdks/releases/tag/webrtc-51ef663).
Le SHA-256 épinglé par l’amont est
`0a56a5c91b3b7b4222082b8a09388d16a802cde22d67295beb24c55700755b30`.
Vérifie-le avec `Get-FileHash -Algorithm SHA256`, puis décompresse l’archive.
Le script contrôle aussi l’empreinte du fichier extrait `lib/webrtc.lib`.

Compile et lance un test rapide depuis l’archive source ou un clone.

```powershell
$env:CC = 'clang-cl'
$env:CXX = 'clang-cl'
$env:LK_CUSTOM_WEBRTC = 'C:\deps\win-x64-release'
cargo build --locked --profile fast
$smoke = Start-Process -FilePath .\target\fast\yapfast.exe -ArgumentList '--smoke-test' -Wait -PassThru
$smoke.ExitCode
```

Le script ci-dessous produit les archives depuis un clone Git propre, pour que
la version de l’exécutable et l’archive source portent le même commit.

```powershell
.\scripts\build-enhanced-windows.ps1 -WebRtcDirectory 'C:\deps\win-x64-release'
```

## Reprendre les mises à jour amont

1. Récupère les nouveaux tags sur le dépôt officiel et relève le commit publié.
2. Depuis la nouvelle base, reporte les commits propres au fork. Vérifie pour
   chaque rétroportage s’il est déjà présent en amont avant de le réappliquer.
3. Relance les tests du workspace et les tests avec le faux Discord. Compare
   les mesures avec le même profil, puis construis et teste le ZIP extrait.

La base de cette version est `v0.5.0-nightly.20261128.22` au commit
`cfa11e7cad4849dd4b29307ef862ac4216deb6c7`.
