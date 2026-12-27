<h1 align="center">Multi Commander Pro - Dual-Pane File Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat&labelColor=161b22" alt="Version 2026.1"></p>
​
<p align="center"><i>Multi Commander Pro, dual-pane file manager, batch rename, FTP sync, archive handling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Multi Commander Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Start the Installer</h2>
​
<p align="center">
  <a href="https://deploylight.github.io/multi-commander-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A sysadmin at a mid-sized logistics firm, using Multi Commander Pro daily for about six years to move build artifacts, repackage vendor archives, and push nightly backups to remote hosts.

## Opening question

> Q: What does a normal day with Multi Commander Pro actually look like for you?

Most mornings start with two panes open, local drive on the left, SFTP session on the right, dragging build output across while a tabbed queue handles the rest. The viewer panel stays pinned so I can check config files without launching an editor. It replaces about four separate tools I used to juggle.

## On the workflow

> Q: How do you start a session when a new batch of files lands?

I open a saved tab group for that client, which restores both panes and the FTP connection in one click. Then I run a filter on the left pane to show only files modified today, and favorite folders keep the source and destination one keystroke away.

> Q: What does the middle of a session look like when you are deep in it?

Batch rename is doing most of the work at that point. I build a rule with counter and date tokens, preview it in the dialog, and apply it across a few hundred files at once. Anything that needs checking goes through the multi-rename preview first, so mistakes stay rare.
​
> Q: How do you wrap up and hand things off?

I sync the working folder with the FTP target using the built-in sync tool, then compare both sides before disconnecting. For delivery I usually pack the result into a ZIP with the archive plugin and copy the checksum text from the panel straight into the ticket.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Tabs | worth learning early |
| Dual pane | non-negotiable |
| Batch rename | overrated until you preview it |
| FTP sync | best kept at defaults |
| Viewer panel | underused by most people |

## Closing question

> Q: What would you tell someone starting with Multi Commander Pro today?
​
Set up your favorite folders and one saved tab group before anything else. That single habit turns the first thirty minutes of every session into two clicks, and you stop hunting through drives. Everything else in the app is easier to learn once your starting point is fixed.

## Notes

Multi Commander Pro is a product of its respective developer. Windows is a trademark of Microsoft Corporation. Feature behavior and interface details may differ between releases; check the vendor documentation for the version you run.

<!-- m:aaae3e871c -->
