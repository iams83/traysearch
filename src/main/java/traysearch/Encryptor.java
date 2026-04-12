package traysearch;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.InvalidAlgorithmParameterException;
import java.security.InvalidKeyException;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

import javax.crypto.BadPaddingException;
import javax.crypto.Cipher;
import javax.crypto.IllegalBlockSizeException;
import javax.crypto.NoSuchPaddingException;
import javax.crypto.spec.IvParameterSpec;
import javax.crypto.spec.SecretKeySpec;

public class Encryptor
{
    static public void runCipher(String pass, int encryptMode, InputStream inputData, OutputStream outputData, long chunkSize)
            throws NoSuchAlgorithmException, NoSuchPaddingException,
            InvalidKeyException, InvalidAlgorithmParameterException, IOException, IllegalBlockSizeException, BadPaddingException
    {
        Cipher cipher = createCipher(pass, encryptMode);

        byte[] buffer = new byte[1024 * 1024];
        
        int totalRead = 0;
        
        int read;
        
        int remainingBytes = chunkSize != -1 ? Math.min(buffer.length, (int) (chunkSize - totalRead)) : buffer.length; 
        
        while (remainingBytes > 0 && (read = inputData.read(buffer, 0, remainingBytes)) != -1)
        {
            if (cipher == null)
                outputData.write(buffer, 0, read);
            else
                outputData.write(cipher.update(buffer, 0, read));
            
            totalRead += read;
            
            remainingBytes = chunkSize != -1 ? Math.min(buffer.length, (int) (chunkSize - totalRead)) : buffer.length;
        }
        
        if (cipher != null)
            outputData.write(cipher.doFinal(new byte[0]));
    }

    static private Cipher createCipher(String pass, int encryptMode)
            throws NoSuchAlgorithmException, NoSuchPaddingException,
            InvalidKeyException, InvalidAlgorithmParameterException
    {
        MessageDigest md5 = MessageDigest.getInstance("MD5");
        md5.update(pass.getBytes(), 0, pass.length());
        byte[] key0 = md5.digest();

        byte[] key = new byte[8];
        for (int i = 0; i < key.length; i ++)
            key[i] = key0[i];

        md5.reset();
        md5.update(key, 0, key.length);
        byte[] iv0 = md5.digest();
        
        byte[] iv = new byte[8];
        for (int i = 0; i < iv.length; i ++)
            iv[i] = iv0[i];

        SecretKeySpec secretKeySpec = new SecretKeySpec(key, "DES");

        Cipher cipher = Cipher.getInstance("DES/CBC/PKCS5Padding");
        cipher.init(encryptMode, secretKeySpec, new IvParameterSpec(iv));
        return cipher;
    }
}
