# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["dirs.ts"]
}
```

# /alias.ts

```ts
export const ALIAS = 'v';
```

# /dirs.ts

```ts
import {Directive, EventEmitter, Input, Output, input, model} from '@angular/core';
import {ALIAS} from './alias';

// NG1054: two decorator inputs share the public name 'v'.
@Directive({selector: '[inputs]'})
export class DuplicateInputs {
  @Input('v') a = '';
  @Input('v') b = '';
}

// NG1054: a `model()` binds the `xChange` output an `@Output()` also binds.
@Directive({selector: '[outputs]'})
export class DuplicateOutputs {
  x = model(0);
  @Output() xChange = new EventEmitter<number>();
}

// NG1054: a signal input aliased to the name of a decorator input.
@Directive({selector: '[signal]'})
export class DuplicateSignalInput {
  @Input() value = '';
  other = input('', {alias: 'value'});
}

// NG1054: an alias read from another file.
@Directive({selector: '[imported]'})
export class DuplicateImportedAlias {
  @Input() v = '';
  @Input(ALIAS) w = '';
}

// No error: an `inputs` metadata entry is not a member declaration.
@Directive({selector: '[metadata]', inputs: ['c: d']})
export class MetadataEntry {
  c = '';
  @Input('d') e = '';
}
```
