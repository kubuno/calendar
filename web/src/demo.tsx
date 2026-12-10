import { useTranslation } from 'react-i18next'
import { FlaskConical } from 'lucide-react'

/** Short explanation shown where an external connection would normally be offered. */
export function DemoNotice({ children }: { children?: React.ReactNode }) {
  const { t } = useTranslation('calendar')
  return (
    <div className="flex items-start gap-2 rounded-lg border border-primary/30 bg-primary/5 px-3 py-2 text-sm text-text-secondary">
      <FlaskConical size={16} className="mt-0.5 flex-shrink-0 text-primary" />
      <div>
        <p className="font-medium text-text-primary">
          {t('calendar_demo_title', { defaultValue: 'Demo calendar' })}
        </p>
        <p className="text-xs leading-relaxed">
          {children ?? t('calendar_demo_body', {
            defaultValue: 'Subscribing to a remote calendar and searching places online are disabled in the demo. The events shown are fictional.',
          })}
        </p>
      </div>
    </div>
  )
}
