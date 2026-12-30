# Example brands

Three businesses that do not exist (*onda* is Spanish for wave, *grapa* for staple and *nácar* for
mother-of-pearl), made to show what the [`brand-kit`](../../skills/brand-kit/SKILL.md)
skill, the [studio](../../studio) and `shiprage pack` produce together.

| | Idea | Device | Manual |
|---|---|---|---|
| [Onda](onda), hairdresser | Hair falls its own way | A lock of five strands | [26 pages](onda/guidelines.pdf) |
| [grapa](grapa), software | Joins what you already use | One bent wire | Standard layout, made by `pack` |
| [nácar](nacar), aesthetic clinic | Layer by layer | Nacre and its pearl | Standard layout, made by `pack` |

Onda exists in two directions: this illustrated kit and the photographic [website](../sites/onda).

Build any of them:

```bash
shiprage pack examples/brands/onda/brand.json -o delivery
```

Font files are not included; each `brand.json` links to their source.
