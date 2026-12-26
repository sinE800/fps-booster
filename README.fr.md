# FPS Booster

**L'optimiseur de jeu qui montre tout ce qu'il fait.**

[![Dernière release](https://img.shields.io/github/v/release/sinE800/fps-booster?label=release&color=38bdf8)](https://github.com/sinE800/fps-booster/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/sinE800/fps-booster/ci.yml?branch=main&label=CI)](https://github.com/sinE800/fps-booster/actions/workflows/ci.yml)
[![Licence : MIT](https://img.shields.io/github/license/sinE800/fps-booster?color=34d399)](LICENSE)
![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![Sans télémétrie](https://img.shields.io/badge/telemetry-none-34d399)

**Français** · [English](README.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Português](README.pt.md)

[![Télécharger fps-booster-windows-x64.exe](https://img.shields.io/badge/T%C3%A9l%C3%A9charger-Windows%20x64%20.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe)

<img src="assets/icon_256.png" width="88" height="88" alt="Icône de FPS Booster">

Un indice de préparation transparent, un boost automatique au lancement de votre jeu et une restauration exacte de chaque changement — même après un crash. Portable, open source (MIT), interface en 5 langues. Sans télémétrie, sans modification du registre, sans fermeture d'application, sans FPS inventés.

Optimiseur de performances pour jeux vidéo sous **Windows 10/11**, écrit en **Rust** avec l'API Win32 (`windows`) et une interface **egui/eframe**.

> **Des preuves, pas des promesses.**

## Pourquoi un autre booster de jeu ?

La plupart des boosters promettent « plus de FPS » et modifient beaucoup de choses derrière un bouton vert : ils ferment des applications, arrêtent des services, touchent aux réglages système — et montrent rarement comment revenir en arrière. FPS Booster parie sur l'inverse : **moins d'actions, toutes expliquées, toujours réversibles.**

| Ce que FPS Booster garantit | Ce que cela signifie pour vous |
| --- | --- |
| **Un score que vous pouvez contrôler** | L'indice de préparation sur 100 provient de 5 critères mesurés. Chaque point est expliqué ; aucun chiffre de FPS n'est inventé. |
| **Un plan avant le clic** | La carte Optimisations liste ce qui va changer, et la barre d'action ne projette que le gain de score déterministe (+15 priorité, +20 alimentation). |
| **Restauration exacte** | Avant chaque changement, la classe de priorité CPU et le mode d'alimentation d'origine sont enregistrés. RESTAURER les remet à l'identique. |
| **Reprise après crash** | Le point de restauration est écrit avant le changement. Si FPS Booster ou Windows est tué, le lancement suivant restaure automatiquement l'état d'origine. |
| **Un boost qui reste dans son périmètre** | Aucune application fermée ni mise en pause, aucune clé de registre modifiée, aucun mode Temps réel, aucun contournement anti-cheat, aucune télémétrie, aucun accès réseau. |
| **Configurer une fois, booster à chaque fois** | Votre jeu cible, vos options et l'auto-boost sont mémorisés entre les lancements. |
| **Un code source que vous pouvez auditer** | Licence MIT, compilé publiquement sur GitHub Actions avec des dépendances verrouillées, une empreinte SHA-256, une attestation de provenance du build et un contrôle CI qui garantit qu'aucune bibliothèque réseau n'entre dans le build Windows. |

**Des preuves, pas des promesses :** après chaque boost, le rapport montre ce qui a changé, avant → après. Vous voulez une preuve de la promesse de reprise ? Lancez un boost, tuez FPS Booster dans le Gestionnaire des tâches, relancez-le : le bandeau de reprise restaure votre état d'origine.

### Nouveau dans la v0.1.0

- **Configurer une fois.** Le jeu cible, les options et l'auto-boost sont enregistrés dans `settings.txt` et restaurés au lancement suivant.
- **Voir le plan.** Un panneau « Ce qui va changer » liste les opérations exactes avant le clic, et la projection de score ne compte que les critères déterministes.
- **Une identité plus claire.** Icône de l'application dans l'Explorateur, la barre des tâches et la fenêtre, logo dans l'en-tête, jauge en arc du score, contraste WCAG AA sur les boutons principaux.
- **Toujours à portée.** La barre BOOSTER/RESTAURER reste visible pendant le défilement. `Ctrl+B` booste, `Ctrl+R` restaure, `F5` actualise.
- **Plus accessible.** La fenêtre principale expose ses contrôles à Windows UI Automation via AccessKit (pas encore vérifié avec un lecteur d'écran).

## Fonctionnalités

| Fonctionnalité | FPS Booster v0.1.0 |
| --- | --- |
| **Indice de préparation transparent** | Score sur 100 calculé à partir de 5 critères mesurés (jeu lancé, priorité CPU, mode d'alimentation, mémoire disponible, nombre de processus). Aucun FPS inventé : chaque point est expliqué. |
| **Plan avant le boost** | Un panneau compact liste ce qui va changer (priorité CPU, mode d'alimentation, nettoyage RAM) et la barre d'action affiche le gain déterministe projeté. |
| **Auto-boost (sentinelle)** | Vous choisissez le jeu une fois. FPS Booster le surveille, applique le boost dès qu'il démarre et restaure dès qu'il se ferme. |
| **Préférences mémorisées** | Le jeu cible, les cases d'options et l'auto-boost sont enregistrés localement (`settings.txt`) et restaurés au lancement suivant. |
| **Restauration exacte** | La classe de priorité CPU d'origine (Idle, Below normal, Normal ou Above normal) et le mode d'alimentation actif d'origine sont mémorisés avant le boost puis remis à l'identique. |
| **Reprise après arrêt forcé** | Le journal de session est écrit avant chaque changement. Si le logiciel est tué, plante ou subit une coupure de courant, l'état d'origine est restauré automatiquement au prochain lancement. |
| **Rapport de session quantifié** | Après chaque boost : cible, indice avant/après, classe de priorité, mode d'alimentation, working set réduit et mémoire disponible. Un clic copie le rapport dans le presse-papiers. |
| **Interface en 5 langues** | Anglais, français, espagnol, allemand et portugais. Détectée depuis Windows, modifiable dans l'en-tête et mémorisée entre les lancements. |
| **Pensé pour l'usage quotidien** | Icône de l'application, logo dans l'en-tête, jauge en arc, barre d'action toujours visible, raccourcis Ctrl+B / Ctrl+R / F5, exposition à Windows UI Automation via AccessKit. |
| **Sécurité par conception** | Aucun processus fermé, aucune modification du registre, aucun mode Temps réel, aucun contournement des anti-cheat. |

## Téléchargement et vérification

L'exécutable Windows x64 est compilé nativement (MSVC) par GitHub Actions et publié dans les [Releases](https://github.com/sinE800/fps-booster/releases/latest) :

- [fps-booster-windows-x64.exe](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe) — application portable ;
- [SHA256SUMS.txt](https://github.com/sinE800/fps-booster/releases/latest/download/SHA256SUMS.txt) — empreinte SHA-256.

```powershell
# 1. Check the checksum (compare with SHA256SUMS.txt)
Get-FileHash .\fps-booster-windows-x64.exe -Algorithm SHA256
certutil -hashfile .\fps-booster-windows-x64.exe SHA256

# 2. Check the build provenance (GitHub CLI 2.50 or newer)
gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
```

1. Téléchargez `fps-booster-windows-x64.exe`.
2. Double-cliquez sur le fichier et acceptez l'invite UAC (administrateur).
3. Sélectionnez le processus du jeu, cochez les options puis cliquez sur **BOOSTER**.
4. Pour le mode sentinelle, cochez **Auto-boost (sentinelle)** : le boost partira tout seul au prochain lancement du jeu.

Le binaire n'est pas signé numériquement : Windows SmartScreen peut afficher un avertissement (« Informations complémentaires » → « Exécuter quand même »). L'empreinte et l'attestation de provenance permettent de confirmer que le fichier a été produit par le workflow de release de ce dépôt.

Les dépendances sont verrouillées dans `Cargo.lock`, mais une recompilation n'est pas garantie identique octet pour octet. Le repère de confiance est l'empreinte SHA-256 publiée et l'attestation de provenance.

Pour publier une nouvelle version, augmentez `version` dans `Cargo.toml`, poussez un tag `v*` ou lancez le workflow **Windows Release** depuis l'onglet Actions sur `main`. Le workflow refuse un tag qui ne correspond pas à `Cargo.toml`, un lancement manuel hors de `main` et tout lancement quand la release existe déjà ; les notes de version viennent de la section correspondante de `CHANGELOG.md`. Il exécute d'abord le formatage, le lint et les tests, compile l'exécutable, calcule son empreinte, atteste la provenance du build et crée la Release.

## Confiance et vérification

Les Releases GitHub de `sinE800/fps-booster` sont le seul canal de téléchargement officiel. D'autres projets portent le même nom et ne sont pas liés à ce dépôt.

| Affirmation | Comment la vérifier |
| --- | --- |
| Open source sous MIT | Lisez `src/` et [LICENSE](LICENSE). |
| Compilé par le workflow de ce dépôt | Lancez `gh attestation verify` et comparez l'empreinte SHA-256 avec `SHA256SUMS.txt` (voir ci-dessus). |
| Aucun accès réseau | L'application n'utilise aucune bibliothèque réseau ; la CI liste l'arbre des dépendances Windows (`cargo tree`) et échoue si une bibliothèque HTTP/TLS/socket apparaît. |
| Données locales uniquement | [PRIVACY.md](PRIVACY.md) liste les petits fichiers texte de `%LOCALAPPDATA%\FPSBooster`. |
| Aucune modification du registre, aucun processus fermé, aucune priorité Temps réel, aucun contournement anti-cheat | Les garanties sont décrites ci-dessous ; les appels Win32 et ce qui n'est jamais appelé sont listés dans [SECURITY.md](SECURITY.md). |
| Non signé numériquement | Le binaire n'est pas signé : SmartScreen peut afficher un avertissement. Il n'y a aucun certificat à vérifier. |

## Comment se compare FPS Booster

Vérifié en décembre 2026 sur les pages des éditeurs et la documentation publique. « Non documenté » signifie qu'aucune garantie publique n'a été trouvée — cela ne prouve pas que la fonction soit absente. Les éditeurs changent les fonctions et les prix : vérifiez avant de choisir.

| | FPS Booster v0.1.0 | Process Lasso | Razer Cortex | Smart Game Booster | Wise Game Booster | ISLC |
| --- | --- | --- | --- | --- | --- | --- |
| Licence / prix | Gratuit, MIT (open source) | Gratuit pour un usage personnel ; Pro en paiement unique | Gratuit (code fermé) | Offre gratuite ; paliers VIP/SVIP payants | Gratuit (code fermé) | Gratuit (code fermé) |
| Open source | Oui | Non | Non | Non | Non | Non |
| Fonction principale | Boost ciblé et réversible + score transparent | Règles CPU par processus, affinités, ProBalance | Boost automatique des jeux, lanceur, clips | Optimisation tout-en-un, pilotes, outils réseau | Nettoyage en un clic : ferme des applications, arrête des services | Vide la liste de veille (standby) |
| Ferme ou met en pause les applications en arrière-plan | Jamais | Non | Oui (arrête les processus non essentiels pendant le jeu) | Oui (fonction premium) | Oui | Non |
| Boost automatique au lancement du jeu | Oui (jeu cible ; restaure à la fermeture) | Règles par processus + ProBalance (toujours actif) | Oui (auto-boost au lancement du jeu) | Non documenté | Non | Fonctionne en continu avec des seuils |
| Score sur 100 avec explications | Oui (5 critères mesurés) | Non | Non | Non | Non | Non |
| Restauration exacte de la classe de priorité et du mode d'alimentation d'origine | Oui, enregistrés avant le changement | Non documenté | Restauration automatique en fin de partie (détails non documentés) | Non documenté | Non documenté | Sans objet |
| Reprise au lancement suivant après un crash ou un arrêt forcé | Oui (journal d'écriture avant) | Non documenté | Non documenté | Non documenté | Non documenté | Sans objet |

### Quel outil pour quel usage

- **Affinité CPU par processus, règles de priorité et ProBalance :** Process Lasso.
- **Lanceur de jeux, arrêt automatique des applications en arrière-plan et clips :** Razer Cortex.
- **Suite tout-en-un avec mises à jour de pilotes et outils réseau :** Smart Game Booster (paliers payants).
- **Nettoyage de la liste de veille (standby) :** ISLC.
- **Un petit outil auditable qui évalue la préparation, montre son plan, booste automatiquement votre jeu cible et rend exactement ce qu'il a changé :** FPS Booster.

FPS Booster ne ferme aucune application et ne modifie pas le registre ; il ne restaure que ses propres changements. De nombreux joueurs peuvent l'utiliser avec les outils ci-dessus.

Sources : [Razer Cortex Booster](https://www.razer.com/cortex/booster), [Process Lasso free vs Pro](https://processlasso.org/help/free-vs-pro), [Smart Game Booster manual](https://www.itopsoftware.com/user-manual/sgb), [Wise Game Booster](https://www.wisecleaner.com/wise-game-booster.html), [Wagnardsoft ISLC](https://www.wagnardsoft.com/).

---

## Langues de l'interface

L'interface, les journaux, les messages d'erreur, les conseils de l'indice de préparation, les noms des modes d'alimentation, le rapport de session et le rapport copié sont disponibles en :

- **English** (`en`)
- **Français** (`fr`)
- **Español** (`es`)
- **Deutsch** (`de`)
- **Português** (`pt`)

Fonctionnement :

- Au premier lancement, FPS Booster lit la langue d'affichage de Windows (`GetUserDefaultUILanguage`) ; une langue non prise en charge retombe sur l'anglais.
- Changez de langue à tout moment avec le sélecteur à côté de la version dans l'en-tête. Les libellés, l'indice de préparation, le rapport du dernier boost, les puces d'état actif et le bandeau de reprise se mettent à jour immédiatement. Les lignes de journal déjà écrites restent telles qu'elles ont été enregistrées. Une ligne de journal confirme le changement.
- Le choix est enregistré dans `%LOCALAPPDATA%\FPSBooster\language.txt` et restauré au lancement suivant. Si la préférence ne peut pas être enregistrée, un avertissement est journalisé au lieu d'un échec silencieux.
- La documentation sur GitHub est disponible en anglais (`README.md`) et dans les quatre autres langues : [Français](README.fr.md) (ce fichier), [Español](README.es.md), [Deutsch](README.de.md), [Português](README.pt.md).

---

## Fonctionnement des optimisations

### Indice de préparation (`src/optimizer/diagnostic.rs`)

La carte **Indice de préparation** affiche une note sur **100 points** et cinq puces détaillées :

| Critère | Points max | Barème |
| --- | ---: | --- |
| Jeu ciblé lancé | 25 | 25 si au moins un processus du jeu cible est actif |
| Priorité CPU du jeu | 15 | 15 si le jeu cible tourne en `HIGH_PRIORITY_CLASS` (0 sans cible lancée ou pour un jeu anti-cheat listé) |
| Mode d'alimentation | 20 | 20 si « Performances élevées » ou « Performances optimales » est actif |
| Mémoire disponible | 25 | 25 dès 50 % libres, 18 dès 35 %, 10 dès 20 %, sinon 3 ; 0 si la mémoire ne peut pas être lue |
| Nombre de processus | 15 | 15 de 1 à 120 processus, 10 jusqu'à 180, 5 jusqu'à 260, sinon 2 ; 0 si la liste est vide |

- Des conseils classés par gain potentiel expliquent quoi faire pour améliorer le score ; les quatre meilleurs conseils sont affichés.
- La mémoire physique est lue avec `GlobalMemoryStatusEx`, le mode d'alimentation actif avec `PowerGetActiveScheme`.
- La priorité CPU est lue depuis la liste de processus déjà collectée : aucun instantané supplémentaire pendant une actualisation ou un cycle d'auto-boost.
- Le score est un indicateur de l'état du système. Ce n'est pas une mesure de FPS en jeu et il ne garantit pas un gain de FPS.
- Un jeu protégé par Vanguard ou Easy Anti-Cheat est signalé : la priorité CPU n'est pas forcée et aucun contournement n'est tenté.

### Priorité CPU (`src/optimizer/process.rs`)

- Les processus sont listés avec `CreateToolhelp32Snapshot`, `Process32FirstW` et `Process32NextW`.
- `set_high_priority("game.exe")` applique **`HIGH_PRIORITY_CLASS`**. Un processus déjà en priorité haute ou temps réel n'est pas touché (jamais rétrogradé).
- Les jeux connus protégés (Vanguard, Easy Anti-Cheat) sont refusés **avant** l'ouverture du moindre processus. Les composants anti-cheat connus (`vgc.exe`, `EasyAntiCheat.exe`, etc.) sont refusés avant tout appel.
- Après `OpenProcess`, le nom de l'exécutable est vérifié de nouveau avec `QueryFullProcessImageNameW` : si Windows a réutilisé le PID pour un autre processus, ce processus est ignoré.
- La classe de priorité d'origine (Idle, Below normal, Normal ou Above normal) est enregistrée dans le journal de session et restaurée par **RESTAURER**, à la fermeture ou lors de la reprise. Si la classe est inconnue, la restauration utilise `NORMAL_PRIORITY_CLASS`.
- **`REALTIME_PRIORITY_CLASS` n'est jamais utilisé** : aucune fonction publique ne permet de le demander ni de le restaurer.
- Les poignées Win32 sont fermées automatiquement (`OwnedHandle`, RAII).
- En cas de `ERROR_ACCESS_DENIED` (code 5), le logiciel ne tente aucun contournement : le refus est classé et signalé.
- L'indice de préparation et la sentinelle réutilisent un seul instantané des processus par cycle.

### Alimentation (`src/optimizer/power.rs`)

- Le mode d'alimentation actif est lu avec `PowerGetActiveScheme` **avant** tout changement. S'il ne peut pas être lu, le changement est refusé (pas de boost sans point de restauration).
- `best_performance_plan()` liste les modes installés (`PowerEnumerate`) puis choisit :
  1. **Performances élevées** (`8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`) s'il est installé ;
  2. sinon **Performances optimales** (`e9a42b02-d5df-448d-aa00-03f14749eb61`) s'il est installé ;
  3. sinon renvoie une erreur claire (`PowerPlanUnavailable`).
- Si le mode performant est déjà actif, rien n'est changé, rien n'est compté comme appliqué et le mode n'est pas « possédé » par FPS Booster.
- Sinon, le GUID d'origine est écrit dans le journal de session avant l'activation, puis **RESTAURER**, la fermeture ou la reprise réactive ce mode exact (même un mode personnalisé). Les anciens journaux de session sans GUID retombent sur **Équilibré**.
- Aucun mode n'est créé, dupliqué ou supprimé par le logiciel.

> Sur certains portables (Modern Standby), « Performances élevées » n'est pas proposé. Vous pouvez créer « Performances optimales » une fois avec `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61`, puis relancer FPS Booster.

### Nettoyage mémoire (`src/optimizer/memory.rs`)

- `clean_background_memory(exclude_exe)` réduit le working set des processus en arrière-plan avec **`EmptyWorkingSet`**, sans jamais fermer de processus.
- Seuls les processus dont le working set atteint au moins **64 Mio** sont réduits : en dessous, il n'y a rien de mesurable à gagner.
- Sont toujours ignorés : le jeu ciblé, FPS Booster lui-même, les processus système critiques (`System`, `Registry`, `csrss.exe`, `lsass.exe`, `dwm.exe`, etc.), les shells interactifs (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`, `SearchHost.exe`, `ApplicationFrameHost.exe`) et les composants anti-cheat.
- Le nom de l'exécutable est vérifié après l'ouverture de chaque processus (réutilisation de PID).
- **Le gain est une estimation.** La valeur affichée est la somme des baisses de working set mesurées avant/après avec `GetProcessMemoryInfo`. Les pages partagées peuvent être comptées dans plusieurs processus, et Windows peut recharger les pages depuis la liste de veille (standby) ou le fichier d'échange. Le rapport affiche aussi la **mémoire physique disponible avant → après** (`GlobalMemoryStatusEx`), que vous pouvez contrôler dans le Gestionnaire des tâches.
- Les accès refusés sont comptés ; les autres processus accessibles sont traités normalement. Une erreur n'est renvoyée que si rien n'a pu être réduit, que certains accès ont été refusés et qu'aucun processus n'a été ignoré parce qu'il était trop petit.

### Reprise après arrêt forcé (`src/optimizer/session.rs`)

- L'état minimal est écrit **avant** chaque changement (journal d'écriture avant) dans `%LOCALAPPDATA%\FPSBooster\session.txt`. Si le journal ne peut pas être écrit, l'optimisation est ignorée : aucun changement n'est fait sans point de restauration.
- Le fichier contient uniquement : la version, le nom du processus ciblé, la classe de priorité précédente, un indicateur d'alimentation active et le GUID du mode d'alimentation d'origine. Le format actuel est la version 2 ; les journaux de version 1 sont encore lus.
- Les écritures sont atomiques : fichier temporaire dans le même dossier, `sync_all`, puis renommage. Les liens symboliques et les points d'analyse sont refusés pour le dossier comme pour le fichier. Le dossier de données est trouvé avec `SHGetKnownFolderPath(FOLDERID_LocalAppData)` ; il n'existe aucun repli vers `%TEMP%`.
- Après une restauration complète, le fichier est supprimé.
- **Au lancement suivant un arrêt forcé** (Gestionnaire des tâches, crash, coupure de courant), FPS Booster détecte le fichier et :
  1. réactive le mode d'alimentation d'origine ;
  2. restaure la classe de priorité d'origine si la cible tourne encore (sinon la priorité est considérée comme restaurée) ;
  3. affiche le bandeau de reprise et journalise l'opération ;
  4. supprime le fichier si tout a réussi. En cas d'échec partiel, le fichier est conservé pour réessayer au prochain lancement et le bandeau est affiché en avertissement.
- Un fichier illisible, trop gros ou d'une version non prise en charge **n'est pas supprimé** : il est renommé `session.bad` (ou `session.bad.<horodatage>` si ce nom existe déjà) et un avertissement est affiché. Aucune restauration automatique n'est faite depuis un fichier invalide.
- Le fichier reste local à la machine et n'est jamais envoyé sur le réseau.

### Rapport de session

- Après chaque boost, une carte **Rapport du dernier boost** résume : cible, indice de préparation avant → après, priorité CPU, mode d'alimentation (avec le mode précédent), working set réduit avec la mémoire disponible avant → après ; une ligne de résultat apparaît quand rien n'a été appliqué.
- Le rapport est construit à partir de données neutres : changer la langue le réaffiche ; le prochain **Copier le rapport** utilise la nouvelle langue.
- Le bouton **Copier le rapport** place un texte prêt à partager dans le presse-papiers. **Masquer** replie la carte ; **Afficher le rapport** la ramène. Le rapport ne couvre que le dernier boost (RESTAURER n'en crée pas).
- Le rapport indique les garanties : aucun processus fermé, aucune modification du registre, restauration exacte disponible.

### Préréglages

Quatre boutons remplissent les cases en un clic :

- **Compétitif** : priorité CPU + mode d'alimentation + nettoyage RAM ;
- **CPU + RAM** : priorité CPU + nettoyage RAM, sans toucher au mode d'alimentation ;
- **Alimentation seule** : mode d'alimentation performant uniquement ;
- **RAM seule** : réduction du working set uniquement.

Les options restent verrouillées pendant une opération et tant qu'un boost est actif, pour éviter tout état incohérent.

### Préférences mémorisées (`src/settings.rs`)

- Le jeu cible, les trois cases d'options et l'auto-boost sont enregistrés dans `%LOCALAPPDATA%\FPSBooster\settings.txt` (format `key=value`, `version=1`).
- Le fichier est lu avec une limite de 1 Kio et écrit atomiquement (fichier temporaire, `sync_all`, renommage) via le même stockage sûr que le journal de session ; les liens et les points d'analyse sont refusés.
- Une version absente ou non prise en charge donne les valeurs par défaut (priorité CPU, mode d'alimentation et nettoyage RAM cochés ; auto-boost désactivé). Les valeurs invalides sont ignorées et une cible enregistrée est validée comme n'importe quel nom de processus.
- Si le fichier ne peut pas être écrit, un avertissement est journalisé et l'application conserve les choix de la session en cours.
- Seules les préférences sont enregistrées : l'état actif du boost reste dans `session.txt`, qui pilote la restauration exacte.

### Aperçu du plan et score projeté

- À l'arrêt, la carte Optimisations affiche **Ce qui va changer** : priorité CPU (`cible → priorité haute`, déjà haute, ou ignorée pour un jeu protégé), mode d'alimentation (changement, déjà optimisé, ou ignoré quand aucun mode performant n'est installé) et nettoyage RAM (estimation, aucune application fermée).
- La barre d'action affiche **Après le boost : X / 100 points (+N)** uniquement pour les critères déterministes : `+15` quand le jeu cible tourne, n'est pas protégé et n'est pas déjà en priorité haute, et `+20` quand un mode performant est installé et inactif. Les points de mémoire et de nombre de processus ne sont jamais projetés.
- Raccourcis clavier : `Ctrl+B` booste, `Ctrl+R` restaure, `F5` actualise. Ils sont ignorés quand un champ texte a le focus ou pendant une opération. Survoler un bouton BOOSTER désactivé explique ce qui manque.

---

## Utilisation

### Boost manuel

1. Lancez le jeu.
2. Lancez FPS Booster et acceptez l'invite UAC.
3. Choisissez la langue dans l'en-tête si nécessaire.
4. Trouvez et sélectionnez le processus du jeu (par exemple `cs2.exe`). Utilisez **Aucune cible** pour effacer la sélection.
5. Cochez les optimisations souhaitées (ou cliquez sur un préréglage). Le panneau « Ce qui va changer » et le score projeté se mettent à jour ; cliquez sur **BOOSTER** (ou appuyez sur `Ctrl+B`).
6. Lisez l'indice de préparation et le rapport de session : chaque étape indique `OK` ou `ERREUR` dans le journal.
7. Cliquez sur **RESTAURER** (ou appuyez sur `Ctrl+R`) ou fermez le logiciel pour revenir à la classe de priorité et au mode d'alimentation d'origine.

### Boost automatique (sentinelle)

1. Sélectionnez le jeu cible et cochez les options souhaitées.
2. Cochez **Auto-boost (sentinelle)**. Le journal confirme la surveillance. La cible, les options et l'auto-boost sont enregistrés et restaurés au lancement suivant.
3. Lancez le jeu : le boost s'applique automatiquement.
4. Fermez le jeu : FPS Booster restaure automatiquement la classe de priorité et le mode d'alimentation d'origine.
5. Pour arrêter la surveillance, restaurez si nécessaire puis décochez l'auto-boost.

L'auto-boost interroge la liste des processus environ toutes les 1,2 s uniquement quand la case est cochée. Une seule tentative est faite par lancement de jeu : un échec (par exemple anti-cheat) ne boucle pas.

---

## Sécurité, confidentialité et limites

- **Pas de contournement des anti-cheat.** Un refus d'accès est journalisé, pas forcé. Les listes de jeux protégés par Vanguard/Easy Anti-Cheat sont **non exhaustives** ; elles améliorent seulement les messages d'erreur et le refus précoce. Un jeu non listé reste protégé de la même manière : le refus d'accès est simplement signalé sans nom d'anti-cheat.
- **Pas de mode Temps réel, pas de fermeture de processus, pas de modification du registre.**
- Le nettoyage RAM est une action ponctuelle : Windows recharge les pages au besoin. Processus système critiques, shells interactifs et jeu ciblé ne sont jamais touchés. Le chiffre affiché est une estimation du working set ; consultez la mémoire disponible avant → après pour une valeur vérifiable.
- Le mode d'alimentation et la classe de priorité CPU sont restaurés à la fermeture normale. Après un arrêt forcé, le journal de session les restaure automatiquement au prochain lancement. Si ce lancement n'a pas lieu, le mode performant peut rester actif entre-temps : vous pouvez aussi remettre « Équilibré » manuellement dans Windows.
- Si le mode d'alimentation d'origine a été supprimé entre-temps, la restauration échoue proprement, le journal de session est conservé et le bandeau de reprise signale l'échec.
- Si une restauration de priorité est refusée de façon persistante (accès refusé), la cible n'est plus suivie et un avertissement explique que le processus garde sa priorité actuelle jusqu'à sa fermeture. Cela évite que RESTAURER reste bloqué.
- L'indice de préparation est un indicateur de l'état du système (cible, priorité, alimentation, mémoire, processus). Ce n'est pas une mesure de FPS en jeu et il ne garantit pas un gain de FPS.
- **Fichiers locaux :** `%LOCALAPPDATA%\FPSBooster\session.txt` contient le nom du processus ciblé, la classe de priorité précédente et le GUID du mode d'alimentation ; `language.txt` contient le code de langue à deux lettres ; `settings.txt` contient le jeu cible, les cases d'options et l'indicateur d'auto-boost. Aucun de ces fichiers n'est chiffré ni signé. Modifier `session.txt` ne peut que demander des actions que le logiciel fait déjà en tant qu'administrateur (une classe de priorité inférieure à High, un changement de mode d'alimentation) ; modifier `settings.txt` ne fait que présélectionner des options. Tous les fichiers sont recréés de façon sûre ; les journaux de session invalides sont mis de côté sous `session.bad`. Voir [PRIVACY.md](PRIVACY.md).
- **Aucune télémétrie, aucun accès réseau.**

### Limites d'accessibilité

- La fenêtre principale est exposée à **Windows UI Automation via AccessKit** (la fonctionnalité `accesskit` d'eframe) : les lecteurs d'écran peuvent découvrir ses libellés et ses contrôles. Cela **n'a pas encore été vérifié avec Narrateur ni NVDA** ; les signalements sont bienvenus.
- Les boutons BOOSTER et RESTAURER utilisent des fonds vert foncé/orange avec un texte blanc (contraste ≈ 5:1, WCAG AA). Le texte informatif fait 13 px ou plus ; le bouton BOOSTER désactivé est gris avec un texte gris au lieu d'un vert vif.
- Le thème est sombre uniquement ; il n'y a ni thème clair ni thème à contraste élevé.
- Clavier : Tab passe d'un widget à l'autre, Entrée/Espace les active ; `Ctrl+B`, `Ctrl+R` et `F5` déclenchent boost, restauration et actualisation. La navigation clavier complète et les contours de focus ne sont pas conçus sur mesure.

---

## Compilation et tests

Prérequis : Rust **1.95 ou plus récent** (le MSRV du projet, également exigé par eframe 0.38.1) et, sur Windows, les outils de build MSVC (Visual Studio Build Tools avec le SDK Windows).

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release
```

L'exécutable est produit dans `target\release\fps-booster.exe`. Windows affiche une demande d'élévation UAC au lancement.

Les dépendances sont verrouillées dans `Cargo.lock` (versionné) ; la CI compile avec `--locked` et Rust 1.95.0. Dépendances principales (`Cargo.toml`) :

```powershell
cargo add eframe@0.38.1 --no-default-features -F glow,default_fonts,accesskit
cargo add windows@0.101.0 -F Win32_Foundation,Win32_Security,Win32_System_Threading,Win32_System_Diagnostics_ToolHelp,Win32_System_ProcessStatus,Win32_System_Power,Win32_System_Registry,Win32_System_SystemInformation,Win32_System_Com,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,Win32_Globalization
cargo add --build embed-resource@3.0.12
```

Les tests unitaires tournent sous Windows (ils appellent des API Win32 et écrivent dans un dossier temporaire) : seuils du score, gain et score projetés, tri des conseils, lecture/écriture du journal de session et des préférences, stockage atomique, validation des noms de processus et classes de priorité, refus anti-cheat, noms des modes d'alimentation, complétude et jetons des 5 tables de langue, rendu localisé du rapport et de la reprise.

### Intégration continue

- `.github/workflows/ci.yml` s'exécute à chaque push sur `main`, sur les pull requests, sur lancement manuel et sur une planification hebdomadaire (audit seulement) :
  - job Windows : `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, build release, puis un contrôle de l'arbre de dépendances (`cargo tree -e normal` pour `x86_64-pc-windows-msvc`, échoue si une bibliothèque HTTP/TLS/socket apparaît).
  - job d'audit : `cargo audit` via `rustsec/audit-check`, avec `checks: write` et `issues: write`.
- `.github/workflows/windows-release.yml` exécute le formatage, le lint et les tests, compile avec `--locked --release`, crée `SHA256SUMS.txt`, atteste la provenance du build, envoie l'artefact et publie la Release à partir de la section correspondante de `CHANGELOG.md` ; le lancement manuel n'est permis que depuis `main`.
- Les workflows épinglent les GitHub Actions par empreinte de commit, utilisent `persist-credentials: false` au checkout, gardent `contents: read` au niveau du workflow et n'accordent `contents: write` qu'au job de release. Dependabot surveille Cargo et GitHub Actions chaque semaine, par groupes.
- Runner : `windows-2022` (épinglé) avec Rust `1.95.0`.

### Élévation administrateur (UAC)

- [`assets/app.manifest`](assets/app.manifest) déclare `requestedExecutionLevel level="requireAdministrator"`, la compatibilité Windows 10/11 et la gestion des DPI.
- [`assets/app.rc`](assets/app.rc) référence ce manifeste comme ressource `RT_MANIFEST` (ID 1).
- [`build.rs`](build.rs) compile et lie cette ressource avec `embed-resource`.

Sur un hôte Windows, un échec d'intégration du manifeste arrête la compilation : aucun binaire sans demande UAC n'est produit. En compilation croisée depuis Linux sans `windres`/`llvm-rc`, la compilation affiche seulement un avertissement (voir « Vérification croisée »).

### Vérification croisée (Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --locked --target x86_64-pc-windows-gnu
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Sans `x86_64-w64-mingw32-windres` ni `llvm-rc`, le manifeste n'est pas intégré en compilation croisée et `build.rs` affiche un avertissement. Avec un outil de ressources (par exemple llvm-mingw dans `PATH`), le manifeste est compilé et une compilation complète peut produire le `.exe`. Les tests unitaires ont besoin d'un hôte Windows (ou de Wine) ; ils tournent en CI sur `windows-2022`.

---

## Arborescence du projet

```text
fps-booster/
├── .github/
│   ├── dependabot.yml        # Weekly Cargo and GitHub Actions updates
│   ├── ISSUE_TEMPLATE/       # Bug report, feature request, protected game forms
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml            # fmt, clippy, tests, build, no-network check, cargo audit
│       └── windows-release.yml  # MSVC build, checksum, provenance, Release
├── assets/
│   ├── app.manifest          # UAC requireAdministrator, DPI, Windows 10/11
│   ├── app.ico               # Multi-size application icon (16, 32, 48, 256)
│   ├── app.rc                # RT_MANIFEST, ICON and VERSIONINFO resources
│   ├── icon_64.rgba          # Raw 64x64 RGBA for the window icon and header logo
│   └── icon_256.png          # Icon preview used in the README
├── src/
│   ├── main.rs               # eframe entry point, single instance, window icon
│   ├── settings.rs           # Remembered target, options and Auto-boost
│   ├── storage.rs            # Known folder, atomic writes, bounded reads, link refusal
│   ├── i18n/                 # Language enum, keys (+ ALL lists), preference file, 5 tables
│   │   └── mod.rs, keys.rs, en_ui.rs, en_msg.rs, fr_ui.rs, fr_msg.rs,
│   │       es_ui.rs, es_msg.rs, de_ui.rs, de_msg.rs, pt_ui.rs, pt_msg.rs
│   ├── ui/
│   │   ├── mod.rs            # eframe::App implementation and panels
│   │   ├── app.rs            # State, recovery, Auto-boost, orchestration
│   │   ├── cards.rs          # Header, recovery banner, target game, readiness score
│   │   ├── options.rs        # Presets, options and Auto-boost
│   │   ├── controls.rs       # Action button, active chips, report and log
│   │   ├── model.rs          # Neutral outcomes, report/recovery rendering, formatting
│   │   ├── style.rs          # Styles and visual components
│   │   └── worker.rs         # Worker thread (write-ahead session, priority, power, RAM)
│   └── optimizer/
│       ├── mod.rs            # Localized typed errors, RAII, Win32 conversions
│       ├── diagnostic.rs     # Readiness score (pure scoring functions + tests)
│       ├── process.rs        # Processes, priority classes, image check, anti-cheat
│       ├── power.rs          # Power plans, saved original GUID
│       ├── memory.rs         # Working set reduction and available memory before/after
│       └── session.rs        # Versioned session log, atomic storage, quarantine
├── build.rs                  # UAC manifest, icon and version resources integration
├── tools/
│   └── make_icon.py          # Generates the icon files (no third-party library)
├── Cargo.toml / Cargo.lock   # Dependencies locked (Rust 1.95)
├── CHANGELOG.md              # Version history
├── SECURITY.md               # Private vulnerability reporting, API audit card
├── PRIVACY.md                # No data collection, list of local files
├── CONTRIBUTING.md           # Build, checks, i18n rules
├── LICENSE                   # MIT
├── README.md                 # English
├── README.fr.md              # Français
├── README.es.md              # Español
├── README.de.md              # Deutsch
└── README.pt.md              # Português
```

## Journal des modifications et licence

- [CHANGELOG.md](CHANGELOG.md) liste les changements des versions v0.1.0, v1.3.1, v1.3.0, v1.2.0, v1.1.0 et v1.0.0.
- Problèmes de sécurité : voir [SECURITY.md](SECURITY.md). N'ouvrez pas d'issue publique pour une vulnérabilité.
- Contributions : voir [CONTRIBUTING.md](CONTRIBUTING.md).
- Licence : [MIT](LICENSE).
