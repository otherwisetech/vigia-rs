# La ligne de commande `vigia`.
cli.usage = Usage : vigia [--db CHEMIN] [--json] <commande>\n\n  list [texte] [--status expired|soon|upcoming|ok|undated] [--owner NOM] [--owner-kind vehicle] [--category ID] [--all]\n  due [--days 30]              ce qui expire dans les N prochains jours (et ce qui a expiré)\n  show <id>                    détails, historique des renouvellements et pièces jointes\n  add "Passeport @Ana 12/05/2031"   ou  add --kind passport --name … --expires …\n  edit <id> [--name … --expires … --owner … --owner-kind company --also-owner … --remove-owner … --host … --lead "90,30,7" --business-days prev:co|next|none …]\n  renew <id> [--expires DATE] [--cost N] [--note TEXTE]\n  delete <id>\n  check <id> | --all           vérifie les domaines (RDAP) et certificats (TLS) par le réseau\n  export csv|ics [FICHIER]     import FICHIER.csv     backup FICHIER.zip\n  entities [--kind vehicle]    personnes, véhicules, entreprises, biens, animaux, numérique\n  entity <id|nom> [--name … --kind … --ident PLAQUE/SIREN --detail … --year … --country …] [--delete]\n  relate <de> <à> [--role owner|member|manager|family|uses|other] [--remove]\n  holidays [--country co,us,us-wy,es,mx,br,ca] [--year 2026]   jours fériés\n  templates [--kind vehicle]   rappels suggérés par type de propriétaire (assurance, vaccins, déclarations…)\n  kinds                        types et leurs rappels par défaut\n  today                        publie les échéances dans la vue Aujourd'hui d'Otherwise Hub\n  sync                         synchronise personnes, véhicules, entreprises… avec le registre partagé (s'il est activé)\n  mcp [--allow-writes | --propose DOSSIER]   serveur MCP sur stdin/stdout (lecture seule ; --propose laisse les changements en propositions pour l'app)\n  path                         la base de données utilisée\n\nDates : 2031-05-12, 12/05/2031, 12 mai 2031, « dans 3 mois ». La base est celle de l'application (ou VIGIA_DB, ou --db).
cli.days_left.one = 1 jour restant
cli.days_left.other = {n} jours restants
cli.days_ago.one = il y a 1 jour
cli.days_ago.other = il y a {n} jours
cli.list.empty = Aucun élément.
cli.due.none.one = Rien n'expire dans le prochain jour.
cli.due.none.other = Rien n'expire dans les {n} prochains jours.
cli.show.renewed = Renouvelé le {on} → {to}
cli.add.done = Ajouté : {line}
cli.renew.done = {name} : renouvelé jusqu'au {date}
cli.delete.done = Supprimé : {name}
cli.export.done = Écrit {file}
cli.import.done.one = 1 élément importé.
cli.import.done.other = {n} éléments importés.
cli.backup.done.one = Sauvegarde écrite dans {file} (1 pièce jointe).
cli.backup.done.other = Sauvegarde écrite dans {file} ({n} pièces jointes).

# errors
cli.err.needs_value = --{option} attend une valeur.
cli.err.bad_date = Date illisible : « {value} ».
cli.err.bad_number = « {value} » n'est pas un nombre.
cli.err.bad_recurrence = Récurrence inconnue « {value} » (none, every:1y, every:6m, wyoming:3, yearly:03-31).
cli.err.bad_kind = Type inconnu « {value} ». Voir `vigia kinds`.
cli.err.bad_category = Catégorie inconnue « {value} ».
cli.err.bad_status = État inconnu « {value} » (expired, soon, upcoming, ok, undated).
cli.err.needs_id = Il manque l'id de l'élément (voir `vigia list`).
cli.err.no_data_dir = Dossier de données introuvable ; utilisez --db.
cli.err.add_usage = Usage : vigia add "Passeport @Ana 12/05/2031" ou vigia add --kind passport --name … --expires …
cli.err.export_usage = Usage : vigia export csv|ics [FICHIER]
cli.err.import_usage = Usage : vigia import FICHIER.csv
cli.err.backup_usage = Usage : vigia backup FICHIER.zip
cli.err.unknown = Commande inconnue « {cmd} ». Essayez `vigia help`.
cli.err.bad_entity_kind = Type de propriétaire inconnu « {value} » (person, vehicle, company, property, pet, digital, other).
cli.err.needs_entity = Lequel ? Indiquez un id ou un nom.
cli.err.no_entity = Rien ne s'appelle « {value} ».
cli.entities.empty = Pas encore de personnes, véhicules ni entreprises.
cli.relate.done = {from} → {to} ({role})
cli.relate.removed = {from} et {to} ne sont plus liés.
cli.entity.items.one = 1 élément
cli.entity.items.other = {n} éléments
cli.err.bad_business_days = Règle de jours ouvrés inconnue « {value} » (prev, next, prev:co, next:us-wy, none).
cli.err.bad_country = Calendrier de jours fériés inconnu « {value} » (co, us, us-wy, es, mx, br, ca).

# Otherwise Apps: Today view and shared registry
cli.today.done.one = 1 événement publié dans la vue Aujourd'hui d'Otherwise Hub.
cli.today.done.other = {n} événements publiés dans la vue Aujourd'hui d'Otherwise Hub.
cli.today.off = La vue Aujourd'hui est désactivée (Réglages de Vigía).
cli.sync.off = Le registre partagé est désactivé. Activez-le dans Otherwise Hub.
cli.sync.done = Registre partagé : {pushed} envoyés, {pulled} reçus, {created} nouveaux.

# tâches en arrière-plan (Otherwise Helper)
cli.bg.reminders_label = Rappels d’échéances
cli.bg.checks_label = Vérification des domaines et certificats
cli.bg.unknown_job = Tâche en arrière-plan inconnue
cli.bg.app_open = Vigía est ouvert et s’en charge
cli.bg.elsewhere = la base de données est ouverte sur {host}
cli.bg.failed = exécution impossible : {error}
cli.bg.no_reminders = aucun rappel en attente
cli.bg.reminded.one = {n} rappel envoyé
cli.bg.reminded.other = {n} rappels envoyés
cli.bg.down = {item} : la vérification a échoué
cli.bg.recovered = {item} répond de nouveau
cli.bg.renewed = {item} renouvelé jusqu’au {date}
cli.bg.failing.one = {n} vérification en échec
cli.bg.failing.other = {n} vérifications en échec
cli.bg.all_ok = toutes les vérifications sont OK
cli.err.needs_template = Il manque le modèle (voir `vigia templates`).
cli.err.bad_template = Modèle inconnu « {value} ». Voir `vigia templates`.
cli.err.needs_owner = Lequel ? Indiquez le propriétaire ({kind}).
