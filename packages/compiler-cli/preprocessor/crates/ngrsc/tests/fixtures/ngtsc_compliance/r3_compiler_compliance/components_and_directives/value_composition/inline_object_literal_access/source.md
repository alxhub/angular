# /tsconfig.json
```json
{
  "compilerOptions": {
    "target": "es2022",
    "module": "esnext",
    "experimentalDecorators": true,
    "emitDecoratorMetadata": false,
    "moduleResolution": "node"
  },
  "files": [
    "inline_object_literal_access.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /inline_object_literal_access.ts
```ts
import {Component, input} from '@angular/core';

@Component({
  template: `<span [title]="{one: 'Hello', two: 'Hola'}[type()]"></span>`,
})
export class Greeting {
  readonly type = input<'one' | 'two'>('one');
}
```
