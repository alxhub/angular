import {Component} from '@angular/core';
import {lazy} from './a';

@Component({
  selector: 'edge-b',
  template: '<p i18n>From b {{ lazy }}</p><p i18n>Broken <span></p>',
})
export class B {
  lazy = lazy;
}

@Component({
  selector: 'edge-b2',
  template: '<p i18n>Second in b</p><!--i18n-->unclosed block',
})
export class B2 {}

@Component({
  selector: 'edge-b3',
  template: '<p i18n="@@123">Numeric custom id again</p><div i18n><span i18n-title title="Attr inside">Inner</span></div>',
})
export class B3 {}
