import { CallToAction, Faq as FaqList, InlineLink, PageHero, Section } from '@/components/website/blocks';
import WebsiteLayout from '@/layouts/WebsiteLayout';
import { faq } from '@/lib/website/faq';

export default function Faq() {
    return (
        <WebsiteLayout>
            <PageHero eyebrow="FAQ" title="Frequently asked questions">
                <p>
                    Can’t find your answer? See <InlineLink href="/support">Support</InlineLink>.
                </p>
            </PageHero>
            <Section id="questions" title="Questions and answers">
                <FaqList entries={faq} />
            </Section>
            <CallToAction />
        </WebsiteLayout>
    );
}
