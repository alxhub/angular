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
    "retry_alias.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /retry_alias.ts
```ts
import { Component } from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error (let err, retry = $reset) {
      <button (click)="retry()">Retry</button>
    }
  `
})
export class TestComponent {}
```
