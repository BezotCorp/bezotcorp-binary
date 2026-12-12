# bezotcorp-binary

[English](../../README.md) · **Français**

Persistance binaire de types compatibles avec Serde, avec identification du schéma, en-têtes versionnés et vérification des sommes de contrôle.

## Installation

```toml
[dependencies]
bezotcorp-binary = "0.1.0"
```

## Exemple

```rust
use bezotcorp_binary::{BinaryDecode, BinaryEncode};

let mut bytes = Vec::new();

42_u32.encode_binary(&mut bytes).unwrap();

let value = u32::decode_binary(&bytes).unwrap();

assert_eq!(value, 42);
```

## Persistance dans des fichiers

Les fonctions `write_binary` et `read_binary` utilisent
`BinaryOptions` pour enregistrer et restaurer des valeurs.

L’exemple précédent illustre l’encodage et le décodage des données.

## Format du conteneur

La première version du conteneur commence par un en-tête de 32 octets.

| Champ                 |   Taille |
| --------------------- | -------: |
| Signature             | 4 octets |
| Version du conteneur  | 2 octets |
| Indicateurs réservés  | 2 octets |
| Identifiant du schéma | 8 octets |
| Taille des données    | 8 octets |
| Somme de contrôle     | 8 octets |

Les données encodées suivent cet en-tête.

## Gestion des schémas

Modifiez l’identifiant du schéma lors d’un changement incompatible
de la structure des données enregistrées.

La somme de contrôle détecte les corruptions accidentelles.
Elle ne fournit aucune authentification cryptographique.

## Gestion des erreurs

`BinaryError` distingue les erreurs d’entrée-sortie, les corruptions,
les incompatibilités de format et les erreurs d’encodage ou de décodage.

## Licence

[Apache-2.0](../../LICENSE)
