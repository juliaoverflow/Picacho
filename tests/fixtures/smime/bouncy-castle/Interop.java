import java.io.*; import java.nio.file.*; import java.security.*; import java.security.cert.*; import java.security.spec.*; import java.util.*;
import org.bouncycastle.asn1.*; import org.bouncycastle.asn1.cms.*; import org.bouncycastle.cms.*; import org.bouncycastle.cms.jcajce.*;
import org.bouncycastle.operator.*; import org.bouncycastle.operator.jcajce.*;
import org.bouncycastle.cert.jcajce.*;
public class Interop {
  static byte[] pem(String f) throws Exception { String s=new String(Files.readAllBytes(Path.of(f))); s=s.replaceAll("-----[^-]+-----","").replaceAll("\\s",""); return Base64.getDecoder().decode(s); }
  static X509Certificate cert(String f) throws Exception { return (X509Certificate)CertificateFactory.getInstance("X.509","BC").generateCertificate(new ByteArrayInputStream(pem(f))); }
  static PrivateKey key(String f) throws Exception { var i=org.bouncycastle.asn1.pkcs.PrivateKeyInfo.getInstance(pem(f)); return new org.bouncycastle.openssl.jcajce.JcaPEMKeyConverter().setProvider("BC").getPrivateKey(i); }
  static void write(String f, byte[] der, String label) throws Exception { Files.writeString(Path.of(f),"-----BEGIN "+label+"-----\n"+Base64.getMimeEncoder(64,"\n".getBytes()).encodeToString(der)+"\n-----END "+label+"-----\n"); }
  public static void main(String[] a) throws Exception {
    Security.addProvider(new org.bouncycastle.jce.provider.BouncyCastleProvider());
    switch(a[0]) {
      case "agree": { // cert schemeOid wrapOid ukmhex|- cipher(cbc|gcm) out
        var c=cert(a[1]); var g=KeyPairGenerator.getInstance(c.getPublicKey().getAlgorithm(),"BC"); var kp=g.generateKeyPair();
        var r=new JceKeyAgreeRecipientInfoGenerator(new ASN1ObjectIdentifier(a[2]),kp.getPrivate(),kp.getPublic(),new ASN1ObjectIdentifier(a[3])).setProvider("BC");
        if(!a[4].equals("-")) r.setUserKeyingMaterial(HexFormat.of().parseHex(a[4]));
        r.addRecipient(c); encrypt(r,a[5],a[6]); break; }
      case "kem": { // cert wrapOid kekbits out cipher
        var c=cert(a[1]); var r=new JceKEMRecipientInfoGenerator(c,new ASN1ObjectIdentifier(a[2])).setProvider("BC").setKDF(new org.bouncycastle.asn1.x509.AlgorithmIdentifier(new ASN1ObjectIdentifier("1.2.840.113549.1.9.16.3.28")));
        encrypt(r,a[3],a[4]); break; }
      case "decrypt": { // cert key file
        var c=cert(a[1]); var k=key(a[2]); var e=pem(a[3]);
        var ci=ContentInfo.getInstance(e); RecipientInformationStore rs; 
        boolean auth=ci.getContentType().getId().equals("1.2.840.113549.1.9.16.1.23");
        if(auth) rs=new CMSAuthEnvelopedData(e).getRecipientInfos(); else rs=new CMSEnvelopedData(e).getRecipientInfos();
        int n=0; for(var i: rs.getRecipients()) { if(!i.getRID().match(new JcaX509CertificateHolder(c))) continue; n++;
          Recipient rec;
          if(i instanceof KEMRecipientInformation) rec= auth? new JceKEMAuthEnvelopedRecipient(k).setProvider("BC") : new JceKEMEnvelopedRecipient(k).setProvider("BC");
          else if(i instanceof KeyAgreeRecipientInformation) rec= auth? new JceKeyAgreeAuthEnvelopedRecipient(k).setProvider("BC") : new JceKeyAgreeEnvelopedRecipient(k).setProvider("BC");
          else rec= auth? new JceKeyTransAuthEnvelopedRecipient(k).setProvider("BC") : new JceKeyTransEnvelopedRecipient(k).setProvider("BC");
          System.out.println("["+rs.size()+" recipients, "+i.getClass().getSimpleName()+"] "+new String(i.getContent(rec)).replace("\r\n","|")); }
        if(n==0) throw new Exception("no recipient"); break; }
      case "sign": { // cert key alg content out
        var c=cert(a[1]); var g=new CMSSignedDataGenerator(); var s=new JcaContentSignerBuilder(a[3]).setProvider("BC").build(key(a[2]));
        var b=new JcaSignerInfoGeneratorBuilder(new JcaDigestCalculatorProviderBuilder().setProvider("BC").build());
        if(a.length>6 && a[6].equals("noattr")) b.setDirectSignature(true);
        g.addSignerInfoGenerator(b.build(s,c));
        g.addCertificate(new JcaX509CertificateHolder(c));
        write(a[5],g.generate(new CMSProcessableByteArray(Files.readAllBytes(Path.of(a[4]))),true).getEncoded("DER"),"CMS"); break; }
      case "verify": { // sigfile contentfile|-
        var sd=a[2].equals("-")? new CMSSignedData(pem(a[1])) : new CMSSignedData(new CMSProcessableByteArray(Files.readAllBytes(Path.of(a[2]))),pem(a[1]));
        for(var si: sd.getSignerInfos().getSigners()) { var h=(org.bouncycastle.cert.X509CertificateHolder)sd.getCertificates().getMatches(si.getSID()).iterator().next();
          System.out.println(si.getEncryptionAlgOID()+" digest "+si.getDigestAlgOID()+" "+si.verify(new JcaSimpleSignerInfoVerifierBuilder().setProvider("BC").build(h))); } break; }
    } }
  static void encrypt(RecipientInfoGenerator r,String cipher,String out) throws Exception {
    byte[] m="Content-Type: text/plain\r\n\r\nFrom Bouncy Castle.\r\n".getBytes();
    if(cipher.equals("gcm")) { var g=new CMSAuthEnvelopedDataGenerator(); g.addRecipientInfoGenerator(r); write(out,g.generate(new CMSProcessableByteArray(m),(OutputAEADEncryptor)new JceCMSContentEncryptorBuilder(CMSAlgorithm.AES256_GCM).setProvider("BC").build()).toASN1Structure().getEncoded("DER"),"CMS"); }
    else { var g=new CMSEnvelopedDataGenerator(); g.addRecipientInfoGenerator(r); write(out,g.generate(new CMSProcessableByteArray(m),new JceCMSContentEncryptorBuilder(CMSAlgorithm.AES256_CBC).setProvider("BC").build()).toASN1Structure().getEncoded("DER"),"CMS"); }
  }
}
