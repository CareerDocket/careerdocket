import { Badge } from '@/components/ui';
import { applicationStatuses, closedStatuses, label } from '@/lib/labels';

export function StatusBadge({ status }: { status: string }) {
    const tone = closedStatuses.includes(status) ? 'closed' : status.startsWith('offer') ? 'good' : 'neutral';

    return <Badge tone={tone}>{label(applicationStatuses, status)}</Badge>;
}
