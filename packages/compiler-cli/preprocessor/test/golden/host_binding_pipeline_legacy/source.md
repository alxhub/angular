# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "angularCompilerOptions": {
    "legacyOptionalChaining": true
  },
  "files": ["host.ts"]
}
```

# /host.ts
```ts
import { Directive } from '@angular/core';

// With legacy optional chaining, host safe reads are expanded into temporaries by the
// pipeline's safe-read and temporary-variable phases, like template bindings.
@Directive({
  selector: '[legacyHost]',
  host: {
    '[title]': 'user?.profile?.name',
    '[attr.data-id]': 'lookup()?.id',
    '[class.has-items]': 'list?.length > 0',
    '(click)': 'user?.select()',
  },
})
export class LegacyHostDirective {
  user: {profile: {name: string} | null; select(): void} | null = null;
  list: string[] | null = null;
  lookup(): {id: string} | null {
    return null;
  }
}
```
