what

navigateur leger pour windows, fait par d4rp, en rust
version 4.2.0
site : whatbrowser.app
discord : discord.gg/whatbrowser

a savoir
- le site saute souvent, si il marche pas reessaie plus tard ou passe par le discord
- le mail jetable peut ne plus marcher des fois, reessaie plus tard
- la partie musique (spotify etc) et le logo ont ete faits avec l'ia


ce que ca fait

vie privee
- zero historique, zero saisie auto, cache vide a chaque lancement
- les cookies partent quand tu fermes l'onglet, sauf les sites ou tu restes connecte
- liens propres : utm, fbclid, si=... enleves, redirections qui pistent sautees
- photos envoyees sans gps ni infos du tel
- ip cachee a webrtc
- https partout
- stream-proof : obs et discord voient pas la fenetre

protection
- anti phishing : faux sites, lettres d'un autre alphabet, marque glissee dans l'adresse
- faux captchas qui copient une commande : bloques
- fichiers pieges (facture.pdf.exe) : le telechargement attend ton accord
- alerte si tu tapes le mot de passe du coffre sur un autre site

coffre a mots de passe
- chiffre (argon2id + xchacha20-poly1305), mot de passe maitre, se verrouille seul
- propose les comptes sur les pages de connexion, garde les nouveaux
- import depuis chrome, edge, brave, firefox, bitwarden, 1password, keepass, proton pass

le reste
- mail jetable de 5 min, le code de verif se copie en un clic
- identite jetable pour les inscriptions
- lecteur musique (spotify, deezer, apple music...) dans sa propre fenetre
- statut discord
- panneau raccourcis app : steam, discord, epic, roblox, tes jeux
- themes, fond image ou video, ton logo, heure et date, fichiers .what a partager
- extensions du chrome web store
- sauvegardes auto (.whatbak)
- mises a jour verifiees (taille, sha256, version)
- 11 langues
- onglets en veille, exe de quelques mo, moteur webview2 deja dans windows


compiler

il faut
- windows 10 ou 11
- rust : https://rustup.rs
- les outils c++ de microsoft (compiler.bat propose de les installer)

ensuite
- double clic sur compiler.bat
- ou cargo build --release
- l'exe arrive dans dist/

au premier lancement l'exe s'ouvre en installeur
dossier par defaut : %localappdata%\programs\what, pas besoin d'admin
"utiliser sans installer" le fait tourner la ou il est, avec un dossier what-data a cote


desinstaller

menu demarrer > what > desinstaller what
ou parametres windows > applications installees > what
tu peux garder tes donnees


licence

gpl v3, voir le fichier license
tu peux modifier et partager what, mais ta version doit rester open source
sous la meme licence et garder le nom de d4rp


----------------------------------------


english

light browser for windows, made by d4rp, in rust
version 4.2.0
site : whatbrowser.app
discord : discord.gg/whatbrowser

good to know
- the site goes down a lot, if it doesnt load try again later or use the discord
- the throwaway email can stop working sometimes, try again later
- the music part (spotify etc) and the logo were made with ai


what it does

privacy
- no history, no autofill, cache wiped at every launch
- cookies are gone when you close the tab, except sites you stay logged in on
- clean links : utm, fbclid, si=... removed, tracking redirects skipped
- photos sent without gps or phone info
- ip hidden from webrtc
- https everywhere
- stream-proof : obs and discord cant see the window

protection
- anti phishing : fake sites, letters from other alphabets, brand names stuck in the address
- fake captchas that copy a command : blocked
- trapped files (invoice.pdf.exe) : the download waits for you
- warning if you type your vault password on another site

password vault
- encrypted (argon2id + xchacha20-poly1305), master password, locks by itself
- offers your accounts on login pages, saves new ones
- import from chrome, edge, brave, firefox, bitwarden, 1password, keepass, proton pass

the rest
- 5 min throwaway email, verification code copied in one click
- throwaway identity for sign ups
- music player (spotify, deezer, apple music...) in its own window
- discord status
- app shortcuts panel : steam, discord, epic, roblox, your games
- themes, image or video background, your logo, clock and date, .what files to share
- extensions from the chrome web store
- auto backups (.whatbak)
- checked updates (size, sha256, version)
- 11 languages
- sleeping tabs, exe of a few mb, webview2 engine already in windows


build

you need
- windows 10 or 11
- rust : https://rustup.rs
- microsoft c++ build tools (compiler.bat offers to install them)

then
- double click compiler.bat
- or cargo build --release
- the exe goes in dist/

on first launch the exe opens as an installer
default folder : %localappdata%\programs\what, no admin needed
"use without installing" runs it where it is, with a what-data folder next to it


uninstall

start menu > what > uninstall what
or windows settings > installed apps > what
you can keep your data


license

gpl v3, see the license file
you can change and share what, but your version has to stay open source
under the same license and keep d4rp's name
