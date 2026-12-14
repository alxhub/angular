# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["controls.component.ts"]
}
```

# /controls.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-controls',
  template: `
    <my-ctl [formField]="f" [title]="t"></my-ctl>
    <input formControlName="first" />
    <input [formControlName]="name" />
    <input [formControl]="control" />
    <span [title]="t"></span>
    <input ngModel name="plain" />
    <input [(ngModel)]="value" />
    <select [ngModel]="value"></select>
    <input [field]="f" />
    <ng-container [formField]="f"></ng-container>
    <textarea [formField]="f" [ngModel]="value"></textarea>
    <span [title]="t"></span>
  `,
  standalone: true,
})
export class ControlsComponent {
  f: any;
  t = '';
  name = 'n';
  control: any;
  value = '';
}
```
