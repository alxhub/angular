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
    "retry_implicit.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /retry_implicit.ts
```ts
import { Component } from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error {
      <button (click)="$reset()">Retry</button>
    }
  `
})
export class TestComponent {}
```
