import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import ReviewTranslationModal from '../ReviewTranslationModal.vue'
import ja from '../../i18n/ja'
import vi from '../../i18n/vi'

const i18n = createI18n({ legacy: false, locale: 'vi', messages: { ja, vi } })

function mountModal(props: Partial<any> = {}) {
  return mount(ReviewTranslationModal, {
    global: { plugins: [i18n] },
    props: {
      taskId: 1,
      currentTitle: 'ログイン',
      currentAssigneeId: 7,
      titleTranslation: 'Đăng nhập',
      descriptionTranslation: 'mô tả',
      commentTranslations: [{ id: 'c:11', text: 'bình luận' }],
      users: [{ id: 7, name: 'A' }, { id: 8, name: 'B' }],
      ...props,
    },
  })
}

describe('ReviewTranslationModal', () => {
  it('assembles a payload with title, comments, unchanged assignee → null', async () => {
    const w = mountModal()
    await w.find('.btn-primary').trigger('click')
    const payload = w.emitted('submit')![0][0] as any
    expect(payload.new_title).toBe('ログイン / Đăng nhập')
    expect(payload.comments).toEqual(['mô tả', 'bình luận'])
    expect(payload.assignee_id).toBeNull()
  })

  it('disables submit when nothing is included', () => {
    const w = mountModal({ titleTranslation: null, descriptionTranslation: null, commentTranslations: [] })
    expect((w.find('.btn-primary').element as HTMLButtonElement).disabled).toBe(true)
  })
})
